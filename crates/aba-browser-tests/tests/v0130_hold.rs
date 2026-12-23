//! 0.13.0: the held button, in headless Chrome under the production CSP (`/data/hold-keys`): when the
//! finger is off (`on_let_go`), a hold that the program ends (`HoldControl`), and the keys that pass an
//! open sheet (`hold_key_over_sheets`, `Shortcut::over_sheets`). Every test reads a log of the page's
//! callbacks: `start`, then `hold` or `release`, then `off`.

use aba_browser_tests::{Session, View, js_string};
use chromiumoxide::cdp::browser_protocol::input::{
    DispatchKeyEventParams, DispatchKeyEventType, DispatchMouseEventParams, DispatchMouseEventType,
    MouseButton,
};

const EN: View = View::phone().lang("en");
const PAGE: &str = "/data/hold-keys";
/// Longer than any hold of the page.
const PAST: u64 = 1300;

fn open() -> Session {
    let mut s = Session::new();
    s.open(PAGE, EN);
    s
}

// ---- hands ------------------------------------------------------------------------------------

fn key(s: &Session, name: &str, kind: DispatchKeyEventType, repeat: bool) {
    let d = chromiumoxide::keys::get_key_definition(name).expect("a key");
    let text = d.text.unwrap_or(d.key);
    let mut event = DispatchKeyEventParams::builder()
        .r#type(kind.clone())
        .key(d.key)
        .code(d.code)
        .windows_virtual_key_code(d.key_code)
        .auto_repeat(repeat);
    if kind == DispatchKeyEventType::KeyDown && text.chars().count() == 1 {
        event = event.text(text);
    }
    let event = event.build().expect("a key event");
    s.block_on(s.page().execute(event)).expect("a key");
}

fn down(s: &Session, name: &str) {
    key(s, name, DispatchKeyEventType::KeyDown, false);
}

fn repeat(s: &Session, name: &str) {
    key(s, name, DispatchKeyEventType::KeyDown, true);
}

fn up(s: &Session, name: &str) {
    key(s, name, DispatchKeyEventType::KeyUp, false);
}

fn mouse(s: &Session, kind: DispatchMouseEventType, (x, y): (f64, f64), buttons: i64) {
    // A move that names a button counts as one with that button down.
    let button = if buttons == 0 && kind == DispatchMouseEventType::MouseMoved {
        MouseButton::None
    } else {
        MouseButton::Left
    };
    let event = DispatchMouseEventParams::builder()
        .r#type(kind)
        .x(x)
        .y(y)
        .buttons(buttons)
        .button(button)
        .click_count(1)
        .build()
        .expect("a mouse event");
    s.block_on(s.page().execute(event)).expect("the mouse");
}

/// Presses the mouse in the middle of `selector` and leaves it down.
fn press(s: &Session, selector: &str) -> (f64, f64) {
    let at = s.middle(selector);
    mouse(s, DispatchMouseEventType::MousePressed, at, 1);
    at
}

fn lift(s: &Session, at: (f64, f64)) {
    mouse(s, DispatchMouseEventType::MouseReleased, at, 0);
}

fn run(s: &Session, script: &str) {
    let _: bool = s.eval(&format!("(() => {{ {script}; return true; }})()"));
}

/// A click by script: what the page itself does, also behind a modal dialog.
fn by_page(s: &Session, id: &str) {
    run(s, &format!("document.getElementById('{id}').click()"));
}

const WINDOW_BLUR: &str = "window.dispatchEvent(new FocusEvent('blur'))";
const TAB_HIDDEN: &str = "Object.defineProperty(document, 'hidden', { value: true, configurable: true }); \
     document.dispatchEvent(new Event('visibilitychange', { bubbles: true })); \
     delete document.hidden";

// ---- what the page saw ------------------------------------------------------------------------

fn log(s: &Session, of: &str) -> String {
    s.text(&format!("#{of}-log")).trim().to_string()
}

fn wait_text(s: &Session, id: &str, said: &str) {
    let found = s.eval::<String>(&format!(
        "(async () => {{ const t = () => document.getElementById('{id}').textContent.trim(); \
         const until = performance.now() + 5000; \
         while (t() !== {} && performance.now() < until) await new Promise(r => setTimeout(r, 10)); \
         return t(); }})()",
        js_string(said)
    ));
    assert_eq!(found, said, "#{id}");
}

fn wait_log(s: &Session, of: &str, said: &str) {
    wait_text(s, &format!("{of}-log"), said);
}

/// Nothing more is said, although there was time for it.
fn stays(s: &Session, of: &str, said: &str, ms: u64) {
    s.sleep_ms(ms);
    assert_eq!(log(s, of), said, "{of}, later");
}

fn dialogs(s: &Session, n: usize) {
    s.wait_until(
        &format!("document.querySelectorAll('dialog[open]').length === {n}"),
        3000,
    );
    // The `close` event of a dialog comes later than its closing: one that is opened again before it
    // would be closed by it.
    let _: bool = s.eval(
        "new Promise(r => requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(() => r(true), 50))))",
    );
}

/// Opens one of the page's dialogs and waits until it is there.
fn open_one(s: &Session, id: &str) {
    let before: usize = s.eval("document.querySelectorAll('dialog[open]').length");
    by_page(s, id);
    dialogs(s, before + 1);
    // The focus goes in, and the page hears of it.
    s.sleep_ms(80);
}

fn holding(s: &Session, id: &str) -> bool {
    s.eval(&format!(
        "document.getElementById('{id}').classList.contains('holding')"
    ))
}

const SIGN: &str = ".over-layer > .hold-over";

fn wait_sign(s: &Session, there: bool) {
    s.wait_until(
        &format!("!!document.querySelector('{SIGN}') === {there}"),
        2000,
    );
}

/// How far a bar is, 0 to 1.
fn bar(s: &Session, of: &str) -> f64 {
    s.eval(&format!(
        "new DOMMatrix(getComputedStyle(document.querySelector('{of} .hold-bar')).transform).a"
    ))
}

/// Notes what the live regions that match `regions` are given to say.
fn listen(s: &Session, regions: &str) {
    run(
        s,
        &format!(
            "window.__said = []; new MutationObserver(all => {{ for (const m of all) {{ \
             const t = m.target.nodeType === 3 ? m.target.parentElement : m.target; \
             if (t?.matches?.({}) && m.addedNodes.length) \
               window.__said.push([...m.addedNodes].map(n => n.textContent).join('')); }} }}) \
             .observe(document.body, {{ childList: true, subtree: true }})",
            js_string(regions)
        ),
    );
}

fn said(s: &Session) -> Vec<String> {
    s.eval("window.__said")
}

// ---- the page ---------------------------------------------------------------------------------

#[test]
fn the_page_is_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page(PAGE);
    for lang in ["en", "de"] {
        for (name, of) in [("e", "kd"), ("r", "kr"), ("g", "kc")] {
            s.open(PAGE, View::small_phone().lang(lang));
            s.assert_no_overflow();
            open_one(&s, "open-sheet");
            down(&s, name);
            wait_sign(&s, true);
            s.sleep_ms(300);
            s.assert_no_overflow();
            s.screenshot(&format!("sign-{of}-{lang}"));
            s.press("Escape");
            up(&s, name);
            s.assert_clean();
        }
    }
}

/// The sign as it looks without colour, in the high legibility mode, and wide and dark.
#[test]
fn the_sign_is_told_without_colour_too() {
    let mut s = Session::new();
    for (name, view) in [
        ("phone", View::phone().lang("en").light()),
        ("dark", View::desktop().lang("en").dark()),
    ] {
        for look in ["plain", "forced", "legible"] {
            for (key, dashed, danger) in [("e", "solid", true), ("r", "dashed", false)] {
                s.open(PAGE, view);
                s.forced_colors(look == "forced");
                if look == "legible" {
                    run(&s, "document.documentElement.classList.add('legible')");
                }
                open_one(&s, "open-sheet");
                down(&s, key);
                wait_sign(&s, true);
                s.sleep_ms(400);
                let edge: String = s.eval(&format!(
                    "getComputedStyle(document.querySelector('{SIGN}')).borderTopStyle"
                ));
                assert_eq!(edge, dashed, "{look} {key}");
                assert_eq!(s.exists(&format!("{SIGN}.error")), danger);
                let seen: Vec<f64> = s.eval(&format!(
                    "(() => {{ const r = document.querySelector('{SIGN} .hold-bar').getBoundingClientRect(); \
                     return [r.width, r.height]; }})()"
                ));
                let high = if look == "legible" { 12.0 } else { 8.0 };
                assert!(seen[0] > 20.0 && seen[1] >= high, "{look} {key}: {seen:?}");
                s.assert_no_overflow();
                s.screenshot(&format!("sign-{name}-{look}-{key}"));
                s.press("Escape");
                up(&s, key);
            }
            s.assert_clean();
        }
        s.forced_colors(false);
    }
}

/// With less motion the sign's bar goes in four steps, as the button's does.
#[test]
fn the_bar_of_the_sign_steps_under_reduced_motion() {
    let mut s = Session::new();
    s.reduced_motion(true);
    s.open(PAGE, EN);
    open_one(&s, "open-sheet");
    down(&s, "e");
    wait_sign(&s, true);
    let timing: String = s.eval(&format!(
        "getComputedStyle(document.querySelector('{SIGN} .hold-bar')).animationTimingFunction"
    ));
    assert!(timing.starts_with("steps(4"), "{timing}");
    wait_log(&s, "kd", "start hold");
    up(&s, "e");
}

// ---- the finger is off -------------------------------------------------------------------------

#[test]
fn the_finger_is_off_after_the_hold_acted() {
    let s = open();
    let mut before = String::new();
    let mut acted = |s: &Session, let_go: &dyn Fn(&Session)| {
        let held = format!("{before}start hold");
        wait_log(s, "lg", &held);
        stays(s, "lg", &held, 1000);
        let_go(s);
        before = format!("{held} off ");
        wait_log(s, "lg", before.trim());
        stays(s, "lg", before.trim(), 100);
    };
    let at = press(&s, "#lg");
    acted(&s, &|s| lift(s, at));
    s.touch(0, &[at]);
    acted(&s, &|s| s.touch(1, &[]));
    // Another button of the page has the Space for its key, as long as it is shown.
    run(
        &s,
        "document.getElementById('ka').closest('.hold').style.display = 'none'",
    );
    s.focus("#lg");
    for name in [" ", "Enter", "l"] {
        down(&s, name);
        acted(&s, &|s| up(s, name));
    }
    s.assert_clean();
}

#[test]
fn what_ends_a_hold_is_not_a_letting_go() {
    type End = fn(&Session, (f64, f64));
    let ends: [(&str, End); 7] = [
        ("Escape", |s, _| s.press("Escape")),
        ("leaving", |s, (x, y)| {
            mouse(s, DispatchMouseEventType::MouseMoved, (x, y + 90.0), 1);
        }),
        ("the focus", |s, _| s.focus("#lg-off-focus")),
        ("a scroll", |s, _| run(s, "window.scrollBy(0, 40)")),
        ("off", |s, _| by_page(s, "lg-disabled")),
        ("busy", |s, _| by_page(s, "lg-busy")),
        ("another label", |s, _| by_page(s, "lg-label")),
    ];
    let mut s = Session::new();
    for (name, end) in ends {
        s.open(PAGE, EN);
        run(
            &s,
            "document.getElementById('lg-shown').id = 'lg-off-focus'",
        );
        let at = press(&s, "#lg");
        wait_log(&s, "lg", "start");
        s.sleep_ms(120);
        end(&s, at);
        wait_log(&s, "lg", "start release");
        // It moves on, and is still down.
        mouse(
            &s,
            DispatchMouseEventType::MouseMoved,
            (at.0 + 3.0, at.1),
            1,
        );
        stays(&s, "lg", "start release", 1000);
        lift(&s, at);
        wait_log(&s, "lg", "start release off");
        s.assert_clean();
        println!("{name}: ok");
    }
    // A second finger, and the first one goes last.
    s.open(PAGE, EN);
    let (x, y) = s.middle("#lg");
    s.touch(0, &[(x, y)]);
    s.sleep_ms(100);
    s.touch(1, &[(x, y), (x, y + 120.0)]);
    wait_log(&s, "lg", "start release");
    stays(&s, "lg", "start release", 1000);
    s.touch(2, &[]);
    wait_log(&s, "lg", "start release off");
    stays(&s, "lg", "start release off", 200);
    // The keys: Escape, and the focus for the one on the button.
    s.open(PAGE, EN);
    let mut before = String::new();
    for name in ["l", "Enter"] {
        s.focus("#lg");
        down(&s, name);
        s.sleep_ms(100);
        if name == "l" {
            s.press("Escape");
        } else {
            s.focus("#lg-busy");
        }
        before.push_str("start release");
        wait_log(&s, "lg", &before);
        repeat(&s, name);
        stays(&s, "lg", &before, 300);
        up(&s, name);
        before.push_str(" off");
        wait_log(&s, "lg", &before);
        before.push(' ');
    }
    s.assert_clean();
}

#[test]
fn off_comes_at_once_when_nobody_will_tell() {
    let mut s = Session::new();
    let ways = [
        ("the window", WINDOW_BLUR),
        ("the tab", TAB_HIDDEN),
        ("taken out", "document.getElementById('lg-shown').click()"),
    ];
    for (name, way) in ways {
        for acted in [false, true] {
            for by_key in [false, true] {
                s.open(PAGE, EN);
                let at = if by_key {
                    down(&s, "l");
                    (0.0, 0.0)
                } else {
                    press(&s, "#lg")
                };
                let first = if acted { "start hold" } else { "start" };
                wait_log(&s, "lg", first);
                run(&s, way);
                let all = if acted {
                    "start hold off"
                } else {
                    "start release off"
                };
                wait_log(&s, "lg", all);
                if by_key {
                    repeat(&s, "l");
                    up(&s, "l");
                } else {
                    lift(&s, at);
                }
                stays(&s, "lg", all, 200);
                println!("{name}, acted {acted}, key {by_key}: ok");
            }
        }
    }
    s.assert_clean();
}

#[test]
fn a_lost_letting_go_locks_nothing() {
    let s = open();
    let at = press(&s, "#lg");
    wait_log(&s, "lg", "start hold");
    // Its up never came. The mouse goes down again.
    mouse(&s, DispatchMouseEventType::MousePressed, at, 1);
    wait_log(&s, "lg", "start hold off start");
    lift(&s, at);
    let mut all = String::from("start hold off start release off");
    wait_log(&s, "lg", &all);
    // The same with the key.
    down(&s, "l");
    all.push_str(" start hold");
    wait_log(&s, "lg", &all);
    down(&s, "l");
    all.push_str(" off start");
    wait_log(&s, "lg", &all);
    // Lost during the hold: it was not held the whole time, so it ends and the new one is from zero.
    s.sleep_ms(500);
    down(&s, "l");
    all.push_str(" release off start");
    wait_log(&s, "lg", &all);
    stays(&s, "lg", &all, 500);
    up(&s, "l");
    all.push_str(" release off");
    wait_log(&s, "lg", &all);
    // Another hand: the key acted and its up is lost, the mouse comes.
    down(&s, "l");
    all.push_str(" start hold");
    wait_log(&s, "lg", &all);
    mouse(&s, DispatchMouseEventType::MousePressed, at, 1);
    all.push_str(" off start");
    wait_log(&s, "lg", &all);
    // The key's up is late: it lets go of nothing.
    up(&s, "l");
    stays(&s, "lg", &all, 100);
    lift(&s, at);
    all.push_str(" release off");
    wait_log(&s, "lg", &all);
    // A move with no button down says that the up was missed.
    let at = press(&s, "#lg");
    all.push_str(" start hold");
    wait_log(&s, "lg", &all);
    mouse(
        &s,
        DispatchMouseEventType::MouseMoved,
        (at.0 + 4.0, at.1),
        0,
    );
    all.push_str(" off");
    wait_log(&s, "lg", &all);
    s.assert_clean();
}

#[test]
fn the_sheet_answers_first() {
    let s = open();
    let yes = "dialog[open] .btn.primary";
    let no = "dialog[open] .btn-row .btn:not(.primary)";
    let mut all = String::new();
    for (answer, end) in [(yes, "hold"), (no, "release")] {
        let at = press(&s, "#lc");
        dialogs(&s, 1);
        lift(&s, at);
        all.push_str("start");
        stays(&s, "lc", &all, 300);
        s.click(answer);
        all.push_str(&format!(" {end} off "));
        wait_log(&s, "lc", all.trim());
        dialogs(&s, 0);
        s.sleep_ms(100);
        // A click without a press: nothing holds it, so both come at the answer.
        by_page(&s, "lc");
        dialogs(&s, 1);
        s.sleep_ms(100);
        all.push_str("start");
        wait_log(&s, "lc", &all);
        s.click(answer);
        all.push_str(&format!(" {end} off "));
        wait_log(&s, "lc", all.trim());
        dialogs(&s, 0);
        s.sleep_ms(100);
    }
    // The finger is still down when the sheet is answered by the page's own yes.
    let at = press(&s, "#lc");
    dialogs(&s, 1);
    run(
        &s,
        &format!("document.querySelector({}).click()", js_string(yes)),
    );
    all.push_str("start hold");
    wait_log(&s, "lc", &all);
    stays(&s, "lc", &all, 200);
    lift(&s, at);
    all.push_str(" off");
    wait_log(&s, "lc", &all);
    s.assert_clean();
}

// ---- ended by the program ----------------------------------------------------------------------

/// Presses `end` on `button` that many ms after the next press.
fn end_after(s: &Session, button: &str, ms: u32) {
    run(
        s,
        &format!(
            "const go = () => setTimeout(() => document.getElementById('{button}').click(), {ms}); \
             const once = {{ capture: true, once: true }}; \
             const off = new AbortController(); once.signal = off.signal; \
             for (const what of ['pointerdown', 'keydown']) \
               addEventListener(what, () => {{ off.abort(); go(); }}, once)"
        ),
    );
}

#[test]
fn an_ended_hold_never_acts() {
    let mut s = Session::new();
    for by_key in [false, true] {
        for ms in [100, 500, 990] {
            s.open(PAGE, EN);
            end_after(&s, "pr-end", ms);
            let at = if by_key {
                down(&s, "p");
                (0.0, 0.0)
            } else {
                press(&s, "#pr")
            };
            wait_log(&s, "pr", "start release");
            assert_eq!(s.text("#pr-ended").trim(), "true");
            assert!(!holding(&s, "pr"));
            for step in 0..30 {
                s.sleep_ms(100);
                if by_key {
                    repeat(&s, "p");
                } else {
                    let to = (at.0 + f64::from(step % 5), at.1);
                    mouse(&s, DispatchMouseEventType::MouseMoved, to, 1);
                }
            }
            assert_eq!(log(&s, "pr"), "start release", "{ms} ms, key {by_key}");
            if by_key {
                up(&s, "p");
            } else {
                lift(&s, at);
            }
            wait_log(&s, "pr", "start release off");
            s.assert_clean();
        }
    }
    // In the gap: the finger is off already, and one that comes back begins a new hold from zero.
    s.open(PAGE, EN);
    let at = press(&s, "#pr");
    s.sleep_ms(700);
    lift(&s, at);
    by_page(&s, "pr-end");
    // Ended by the program, not by the gap that runs out, which would write the same log.
    assert_eq!(s.text("#pr-ended").trim(), "true");
    wait_log(&s, "pr", "start release off");
    press(&s, "#pr");
    wait_log(&s, "pr", "start release off start");
    stays(&s, "pr", "start release off start", 700);
    lift(&s, at);
    wait_log(&s, "pr", "start release off start release off");
    // While the sheet asks, with a yes in the same moment, before and after.
    let mut all = String::new();
    // Behind the modal dialog the alert is not heard, so the reason is said once it has closed.
    listen(&s, "[role=alert]");
    for (first, second, acts) in [("end", "yes", false), ("yes", "end", true)] {
        let at = press(&s, "#pa");
        dialogs(&s, 1);
        lift(&s, at);
        let click = |what: &str| match what {
            "end" => "document.getElementById('pa-end').click()".to_string(),
            _ => "document.querySelector('dialog[open] .btn.danger').click()".to_string(),
        };
        run(&s, &format!("{}; {}", click(first), click(second)));
        all.push_str(if acts {
            " start hold off"
        } else {
            " start release off"
        });
        wait_log(&s, "pa", all.trim());
        dialogs(&s, 0);
        stays(&s, "pa", all.trim(), 700);
    }
    assert_eq!(s.text("#pa-ended").trim(), "true false");
    assert_eq!(said(&s), ["The drain is open"]);
    s.assert_clean();
}

#[test]
fn a_late_answer_ends_no_other_press() {
    let s = open();
    let at = press(&s, "#pr");
    s.sleep_ms(100);
    s.press("Escape");
    lift(&s, at);
    wait_log(&s, "pr", "start release off");
    press(&s, "#pr");
    wait_log(&s, "pr", "start release off start");
    by_page(&s, "pr-old");
    assert_eq!(s.text("#pr-ended").trim(), "false");
    assert!(holding(&s, "pr"));
    wait_log(&s, "pr", "start release off start hold");
    lift(&s, at);
    let mut all = String::from("start release off start hold off");
    wait_log(&s, "pr", &all);
    // The same words twice in a row.
    listen(&s, "#pr-place [role=alert]");
    for _ in 0..2 {
        let at = press(&s, "#pr");
        s.sleep_ms(100);
        by_page(&s, "pr-end");
        all.push_str(" start release");
        wait_log(&s, "pr", &all);
        lift(&s, at);
        all.push_str(" off");
        wait_log(&s, "pr", &all);
    }
    assert_eq!(s.text("#pr-ended").trim(), "false true true");
    assert_eq!(said(&s), ["The drain is open", "The drain is open"]);
    s.assert_clean();
}

#[test]
fn an_end_after_the_act_changes_nothing() {
    let s = open();
    let at = press(&s, "#pr");
    wait_log(&s, "pr", "start hold");
    by_page(&s, "pr-end");
    assert_eq!(s.text("#pr-ended").trim(), "false");
    lift(&s, at);
    wait_log(&s, "pr", "start hold off");
    by_page(&s, "pr-end");
    s.sleep_ms(100);
    // The button is gone, and so is its press.
    let at = press(&s, "#pr");
    wait_log(&s, "pr", "start hold off start");
    by_page(&s, "pr-shown");
    wait_log(&s, "pr", "start hold off start release off");
    by_page(&s, "pr-end");
    wait_text(&s, "pr-ended", "false false false");
    lift(&s, at);
    by_page(&s, "pr-shown");
    s.wait_for("#pr", 2000);
    s.sleep_ms(100);
    assert!(!s.text("#pr-place").contains("The drain is open"));
    assert_eq!(s.text("#pr-place [role=alert]"), "");
    s.assert_clean();
}

/// Reads the boxes that must not move, at every frame.
fn watch(s: &Session) {
    run(
        s,
        "const w = window.__watch = { seen: new Set(), on: true }; \
         const read = () => { if (!w.on) return; \
           const o = document.querySelector('#pr-place').getBoundingClientRect(); \
           w.seen.add(JSON.stringify(['#pr', '#pr-place .hold', '#pr-place .hold-hint', '#pr-after'].map(q => { \
             const r = document.querySelector(q).getBoundingClientRect(); \
             return [r.left - o.left, r.top - o.top, r.width, r.height].map(n => Math.round(n * 10)); }))); \
           requestAnimationFrame(read); }; read()",
    );
}

#[test]
fn the_reason_stands_where_the_hint_was() {
    let mut s = Session::new();
    let shown = |s: &Session| -> String { s.text("#pr-place .hold-now") };
    let hint = "Hold for 1 s, here or with the key P";
    for font in ["", "Verdana"] {
        for (button, text) in [
            ("pr-end", "The drain is open"),
            (
                "pr-long",
                "The lower basin is still full and the drain has not",
            ),
        ] {
            s.open(PAGE, View::small_phone().lang("en"));
            if !font.is_empty() {
                run(&s, &format!("document.body.style.fontFamily = '{font}'"));
            }
            // Two lines of room at least before anything happened.
            let room: Vec<f64> = s.eval(
                "(() => { const h = document.querySelector('#pr-place .hold-hint'); \
                 return [h.getBoundingClientRect().height, parseFloat(getComputedStyle(h).lineHeight)]; })()",
            );
            assert!(room[0] >= 2.0 * room[1] - 0.5, "{room:?}");
            assert_eq!(shown(&s), hint);
            listen(&s, "#pr-place [role=alert]");
            watch(&s);
            let at = press(&s, "#pr");
            s.sleep_ms(200);
            by_page(&s, button);
            wait_log(&s, "pr", "start release");
            assert!(shown(&s).starts_with(text), "{}", shown(&s));
            // Longer than it takes to read, and the finger is still down.
            s.sleep_ms(3300);
            assert!(shown(&s).starts_with(text), "until the finger is off");
            // The whole text for a pointer and for a screen reader; what is seen lies in the hint's box.
            let whole = shown(&s);
            assert_eq!(
                s.attr("#pr-place .hold-now", "title").as_deref(),
                Some(whole.as_str())
            );
            assert_eq!(whole.chars().count() == 200, button == "pr-long");
            let inside: bool = s.eval(
                "(() => { const [a, b] = ['.hold-now', '.hold-hint'].map(q => \
                   document.querySelector('#pr-place ' + q).getBoundingClientRect()); \
                 return a.top >= b.top - 0.5 && a.bottom <= b.bottom + 0.5 && a.left >= b.left - 0.5 && a.right <= b.right + 0.5; })()",
            );
            assert!(inside);
            lift(&s, at);
            wait_log(&s, "pr", "start release off");
            s.wait_until(
                &format!(
                    "document.querySelector('#pr-place .hold-now').textContent === {}",
                    js_string(hint)
                ),
                500,
            );
            assert_eq!(said(&s), [whole]);
            // Let go at once: it stands for three seconds, and the next hold clears it.
            let at = press(&s, "#pr");
            by_page(&s, button);
            lift(&s, at);
            s.sleep_ms(2500);
            assert!(shown(&s).starts_with(text), "long enough to be read");
            press(&s, "#pr");
            s.wait_until(
                &format!(
                    "document.querySelector('#pr-place .hold-now').textContent === {}",
                    js_string(hint)
                ),
                500,
            );
            // Without a reason the usual hint stands out.
            by_page(&s, "pr-empty");
            s.wait_for("#pr-place .hold-hint.again", 500);
            assert_eq!(shown(&s), hint);
            lift(&s, at);
            s.sleep_ms(100);
            // And where nobody presses again, the usual hint comes back by itself.
            let at = press(&s, "#pr");
            by_page(&s, button);
            lift(&s, at);
            assert!(shown(&s).starts_with(text), "{}", shown(&s));
            s.wait_until(
                &format!(
                    "document.querySelector('#pr-place .hold-now').textContent === {}",
                    js_string(hint)
                ),
                4000,
            );
            let layouts: Vec<String> =
                s.eval("(() => { window.__watch.on = false; return [...window.__watch.seen]; })()");
            assert_eq!(layouts.len(), 1, "{font} {button}: {layouts:?}");
            // The picture last: it draws the page in another size for a moment.
            let at = press(&s, "#pr");
            by_page(&s, button);
            s.screenshot(&format!("reason-{button}-{font}"));
            lift(&s, at);
            s.assert_no_overflow();
            s.assert_clean();
        }
    }
}

// ---- keys over a sheet -------------------------------------------------------------------------

#[test]
fn without_the_prop_no_key_passes_a_sheet() {
    let s = open();
    down(&s, "n");
    wait_log(&s, "kn", "start");
    up(&s, "n");
    wait_log(&s, "kn", "start release off");
    s.press("x");
    s.press("s");
    wait_text(&s, "ran", "mark behind");
    open_one(&s, "open-sheet");
    s.hold_key("n", PAST);
    s.press("x");
    assert_eq!(log(&s, "kn"), "start release off");
    // Of two shortcuts on one key the one that passes is taken.
    s.press("s");
    s.press("2");
    wait_text(&s, "ran", "mark behind stop two");
    dialogs(&s, 1);
    // One that opens during the hold ends it when the time is up, as before.
    s.press("Escape");
    dialogs(&s, 0);
    down(&s, "n");
    wait_log(&s, "kn", "start release off start");
    open_one(&s, "open-sheet");
    wait_log(&s, "kn", "start release off start release");
    assert_eq!(s.count(SIGN), 0);
    up(&s, "n");
    wait_log(&s, "kn", "start release off start release off");
    s.assert_clean();
}

#[test]
fn the_key_holds_the_button_under_a_sheet() {
    let mut s = Session::new();
    for (name, openers) in [
        ("a sheet", &["open-sheet"][..]),
        ("two", &["open-sheet", "open-upper"][..]),
        ("a question", &["open-asks"][..]),
        ("a choice", &["open-choice"][..]),
        ("the pictures", &["open-pictures"][..]),
        ("another button's second step", &["kr"][..]),
    ] {
        s.open(PAGE, EN);
        for opener in openers {
            open_one(&s, opener);
        }
        // Not in the text field, if there is one.
        run(
            &s,
            "[...document.querySelectorAll('dialog[open]')].at(-1).querySelector('button')?.focus(); \
             window.__focus = document.activeElement",
        );
        down(&s, "e");
        wait_log(&s, "kd", "start");
        repeat(&s, "e");
        wait_log(&s, "kd", "start hold");
        repeat(&s, "e");
        stays(&s, "kd", "start hold", 300);
        up(&s, "e");
        wait_log(&s, "kd", "start hold off");
        dialogs(&s, openers.len());
        assert!(
            s.eval::<bool>("document.activeElement === window.__focus"),
            "{name}: the focus went"
        );
        s.assert_clean();
        println!("{name}: ok");
    }
}

#[test]
fn the_key_does_not_pass_an_app_s_own_dialog() {
    let mut s = Session::new();
    for (name, openers) in [
        ("alone", &["open-own"][..]),
        ("over a sheet", &["open-sheet", "open-own"][..]),
        ("under a sheet", &["open-own", "open-sheet"][..]),
    ] {
        s.open(PAGE, EN);
        for opener in openers {
            open_one(&s, opener);
        }
        run(&s, "document.activeElement?.blur()");
        s.hold_key("e", PAST);
        s.press("s");
        assert_eq!(log(&s, "kd"), "", "{name}");
        assert_eq!(s.text("#ran").trim(), "", "{name}");
        // It shuts, and the kit's own may stay.
        by_page(&s, "shut-own");
        dialogs(&s, openers.len() - 1);
        s.sleep_ms(80);
        down(&s, "e");
        wait_log(&s, "kd", "start");
        // Opened during the hold it ends it, well before the time is up.
        by_page(&s, "open-own");
        s.wait_until(
            "document.getElementById('kd-log').textContent.trim() === 'start release'",
            600,
        );
        stays(&s, "kd", "start release", PAST);
        up(&s, "e");
        wait_log(&s, "kd", "start release off");
        s.assert_clean();
    }
}

/// Whether the sign is the topmost thing in its middle. It takes no press, so that is switched on for
/// the question only.
fn sign_is_on_top(s: &Session) -> bool {
    s.eval(&format!(
        "(() => {{ const n = document.querySelector('{SIGN}'); const r = n.getBoundingClientRect(); \
         n.style.pointerEvents = 'auto'; \
         const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2); \
         n.style.pointerEvents = ''; return n.contains(hit); }})()"
    ))
}

#[test]
fn the_sign_lies_over_the_sheet() {
    let mut s = Session::new();
    for view in [EN, View::desktop().lang("en")] {
        s.open(PAGE, view);
        listen(&s, ".over-layer > [role=alert]");
        assert_eq!(s.count(SIGN), 0);
        // On the page nothing covers it.
        down(&s, "e");
        wait_log(&s, "kd", "start");
        s.sleep_ms(100);
        assert_eq!(s.count(SIGN), 0);
        // A sheet that opens during the hold gets the sign, whose bar starts at the part that is held.
        open_one(&s, "open-sheet");
        wait_sign(&s, true);
        let (sign, button) = (bar(&s, SIGN), bar(&s, "#kd"));
        assert!((sign - button).abs() < 0.12, "{sign} {button}");
        wait_log(&s, "kd", "start hold");
        wait_sign(&s, false);
        up(&s, "e");
        wait_log(&s, "kd", "start hold off");
        // From the start.
        run(&s, "document.activeElement?.blur(); window.__said = []");
        run(
            &s,
            "window.__half = null; addEventListener('keydown', () => setTimeout(() => { \
             const b = document.querySelector('.over-layer .hold-bar'); \
             window.__half = b && new DOMMatrix(getComputedStyle(b).transform).a; }, 500), { capture: true, once: true })",
        );
        down(&s, "e");
        wait_sign(&s, true);
        assert!(sign_is_on_top(&s));
        let text = s.text(SIGN);
        assert!(
            text.contains("Stop the turbine")
                && text.contains("Held with the key E. Let go to stop."),
            "{text}"
        );
        // A press through it goes to the sheet, and the sign takes no focus.
        let at = s.middle(SIGN);
        let through: bool = s.eval(&format!(
            "!document.elementFromPoint({}, {}).closest('.over-layer')",
            at.0, at.1
        ));
        assert!(through, "the sign takes the press");
        s.wait_until("window.__half !== null", 2000);
        let half: f64 = s.eval("window.__half");
        assert!((0.3..0.7).contains(&half), "at half the time: {half}");
        wait_log(&s, "kd", "start hold off start hold");
        wait_sign(&s, false);
        up(&s, "e");
        assert_eq!(
            said(&s),
            ["Stop the turbine. Held with the key E. Let go to stop."],
            "said once"
        );
        dialogs(&s, 1);
        // Too short: the sign says how long, for three seconds. In the gap its bar stands still.
        down(&s, "e");
        wait_sign(&s, true);
        s.sleep_ms(200);
        up(&s, "e");
        s.sleep_ms(50);
        let first = bar(&s, SIGN);
        s.sleep_ms(150);
        let second = bar(&s, SIGN);
        assert!((first - second).abs() < 0.001, "{first} {second}");
        wait_log(&s, "kd", "start hold off start hold off start release off");
        assert!(
            s.text(SIGN)
                .contains("Hold for 1 s, here or with the key E")
        );
        s.sleep_ms(2000);
        assert_eq!(s.count(SIGN), 1);
        s.wait_until(&format!("!document.querySelector('{SIGN}')"), 1500);
        // The program ends it: the sign says why, and only the sign.
        listen(&s, "[role=alert], [role=status]");
        down(&s, "g");
        wait_sign(&s, true);
        s.sleep_ms(400);
        by_page(&s, "kc-end");
        wait_log(&s, "kc", "start release");
        s.wait_until(
            &format!("document.querySelector('{SIGN}').textContent.includes('The drain is open')"),
            500,
        );
        s.sleep_ms(3300);
        assert_eq!(s.count(SIGN), 1, "until the key is up");
        up(&s, "g");
        wait_sign(&s, false);
        assert_eq!(
            said(&s),
            [
                "Close the gate. Held with the key G. Let go to stop.",
                "Close the gate. The drain is open"
            ]
        );
        // The last sheet closes during the hold: it goes on, and the sign goes.
        down(&s, "e");
        wait_sign(&s, true);
        by_page(&s, "shut-sheet");
        wait_sign(&s, false);
        assert!(holding(&s, "kd"));
        wait_log(
            &s,
            "kd",
            "start hold off start hold off start release off start hold",
        );
        up(&s, "e");
        // A button in the uppermost sheet itself is not covered.
        open_one(&s, "t-sheet");
        down(&s, "t");
        wait_log(&s, "t3", "start");
        s.sleep_ms(150);
        assert_eq!(s.count(SIGN), 0);
        wait_log(&s, "t3", "start hold");
        up(&s, "t");
        s.assert_clean();
    }
}

/// A second step: the button's own sheet comes over the other one, and the key does nothing in it.
#[test]
fn the_second_step_comes_over_the_sheet() {
    let s = open();
    open_one(&s, "open-sheet");
    run(&s, "document.activeElement?.blur()");
    down(&s, "r");
    wait_sign(&s, true);
    dialogs(&s, 2);
    wait_sign(&s, false);
    up(&s, "r");
    s.hold_key("r", PAST);
    assert_eq!(log(&s, "kr"), "start");
    s.click("dialog[open] dialog[open] .btn.primary, #kr ~ dialog[open] .btn.primary");
    wait_log(&s, "kr", "start hold off");
    dialogs(&s, 1);
    s.assert_clean();
}

#[test]
fn escape_under_a_sheet() {
    let s = open();
    open_one(&s, "open-sheet");
    s.press("Escape");
    dialogs(&s, 0);
    assert_eq!(s.text("#ran").trim(), "", "no shortcut");
    s.press("Escape");
    wait_text(&s, "ran", "escape");
    open_one(&s, "open-sheet");
    run(&s, "document.activeElement?.blur()");
    down(&s, "e");
    wait_log(&s, "kd", "start");
    s.press("Escape");
    wait_log(&s, "kd", "start release");
    s.sleep_ms(200);
    dialogs(&s, 1);
    up(&s, "e");
    wait_log(&s, "kd", "start release off");
    s.press("Escape");
    dialogs(&s, 0);
    assert_eq!(s.text("#ran").trim(), "escape");
    // As a key for a hold it is none.
    down(&s, "Escape");
    s.sleep_ms(600);
    up(&s, "Escape");
    assert_eq!(log(&s, "es"), "");
    assert_eq!(s.attr("#es", "aria-keyshortcuts"), None);
    let hint = s.text("[data-state='escape'] .hold-hint");
    assert_eq!(hint, "Hold for 0.3 s");
    s.assert_clean();
}

#[test]
fn keys_the_sheet_uses_do_not_pass() {
    let s = open();
    for name in [" ", "Enter"] {
        open_one(&s, "open-sheet");
        s.focus("dialog[open] .sheet-head .icon-btn");
        s.press(name);
        dialogs(&s, 0);
    }
    assert_eq!(log(&s, "ka"), "");
    open_one(&s, "open-paged");
    for page in 2..=3 {
        s.press("ArrowRight");
        s.wait_until(
            &format!("document.querySelector('dialog[open] h2').textContent === 'Page {page}'"),
            1000,
        );
    }
    s.press("+");
    s.hold_key(" ", PAST);
    assert_eq!((log(&s, "ka").as_str(), s.text("#ran").trim()), ("", ""));
    s.assert_clean();
}

#[test]
fn typing_in_a_sheet_is_typing() {
    let s = open();
    open_one(&s, "open-sheet");
    s.focus("#remark");
    for name in ["e", "s", "2", "g"] {
        s.press(name);
    }
    down(&s, "r");
    assert_eq!(
        s.eval::<String>("document.getElementById('remark').value"),
        "es2gr"
    );
    // Still down when the field loses the focus: only repeats come, and they begin nothing.
    s.focus("dialog[open] .sheet-head .icon-btn");
    for _ in 0..12 {
        repeat(&s, "r");
        s.sleep_ms(100);
    }
    up(&s, "r");
    for of in ["kd", "kr", "kc"] {
        assert_eq!(log(&s, of), "");
    }
    assert_eq!(s.text("#ran").trim(), "");
    down(&s, "e");
    wait_log(&s, "kd", "start");
    up(&s, "e");
    s.assert_clean();
}

#[test]
fn a_covered_button_that_cannot_be_held_is_not() {
    let s = open();
    open_one(&s, "open-upper");
    let ways = [
        ("disabled", "document.getElementById('cn-disabled').click()"),
        ("busy", "document.getElementById('cn-busy').click()"),
        ("fieldset", "document.getElementById('cn-fieldset').click()"),
        (
            "display",
            "const p = document.getElementById('cn-place'); p.style.display = p.style.display ? '' : 'none'",
        ),
        (
            "visibility",
            "const p = document.getElementById('cn-place'); p.style.visibility = p.style.visibility ? '' : 'hidden'",
        ),
        (
            "inert",
            "const p = document.getElementById('cn-place'); p.inert = !p.inert",
        ),
        ("taken out", "document.getElementById('cn-shown').click()"),
    ];
    let mut all = String::new();
    for (name, flip) in ways {
        // Before the press.
        run(&s, flip);
        s.sleep_ms(50);
        s.hold_key("c", 800);
        assert_eq!(log(&s, "cn"), all.trim(), "{name}: it began");
        run(&s, flip);
        s.sleep_ms(50);
        // During it.
        down(&s, "c");
        all.push_str(" start");
        wait_log(&s, "cn", all.trim());
        s.sleep_ms(100);
        run(&s, flip);
        s.wait_until(
            &format!(
                "document.getElementById('cn-log').textContent.trim().startsWith({})",
                js_string(&format!("{} release", all.trim()))
            ),
            2000,
        );
        up(&s, "c");
        all.push_str(" release off");
        wait_log(&s, "cn", all.trim());
        stays(&s, "cn", all.trim(), 300);
        run(&s, flip);
        s.sleep_ms(50);
        println!("{name}: ok");
    }
    // And one that can be held is.
    s.hold_key("c", 900);
    all.push_str(" start hold off");
    wait_log(&s, "cn", all.trim());
    s.assert_clean();
}

#[test]
fn one_key_starts_one_hold() {
    let s = open();
    let logs = |s: &Session| (log(s, "t1"), log(s, "t2"), log(s, "t3"));
    let are = |s: &Session, a: &str, b: &str, c: &str| {
        assert_eq!(logs(s), (a.to_string(), b.to_string(), c.to_string()));
    };
    let once = "start hold off";
    s.hold_key("t", 800);
    are(&s, once, "", "");
    by_page(&s, "t1-off");
    s.sleep_ms(50);
    s.hold_key("t", 800);
    are(&s, once, once, "");
    open_one(&s, "t-sheet");
    s.hold_key("t", 800);
    are(&s, once, once, once);
    // The one a person sees is off: none of those behind it is held in its place.
    by_page(&s, "t3-off");
    by_page(&s, "t1-off");
    s.sleep_ms(50);
    s.hold_key("t", 800);
    are(&s, once, once, once);
    // The sheet's own button lacks the prop: the key is nobody's, it does not fall through to the
    // covered buttons that have it.
    s.press("Escape");
    dialogs(&s, 0);
    by_page(&s, "t1-off");
    by_page(&s, "t2-off");
    open_one(&s, "t-silent");
    s.hold_key("t", 800);
    are(&s, once, once, once);
    assert_eq!(log(&s, "t4"), "");
    // The Space of the page goes to its button, not also to the one that has the focus.
    s.press("Escape");
    dialogs(&s, 0);
    s.focus("#t1");
    s.hold_key(" ", PAST);
    are(&s, once, once, once);
    assert_eq!(log(&s, "ka"), once);
    s.assert_clean();
}

#[test]
fn a_context_menu_elsewhere_ends_a_hold() {
    let s = open();
    let menu = |s: &Session, on: &str, held_back: bool| {
        run(
            s,
            &format!(
                "const e = document.querySelector('{on}'); \
                 if ({held_back}) e.addEventListener('contextmenu', ev => ev.preventDefault(), {{ once: true }}); \
                 e.dispatchEvent(new MouseEvent('contextmenu', {{ bubbles: true, cancelable: true }}))"
            ),
        );
    };
    // On the button it is a long touch, and none opens.
    let at = press(&s, "#lg");
    menu(&s, "#lg", false);
    wait_log(&s, "lg", "start hold");
    lift(&s, at);
    let mut all = String::from("start hold off");
    wait_log(&s, "lg", &all);
    down(&s, "l");
    menu(&s, "#lg", false);
    all.push_str(" start hold");
    wait_log(&s, "lg", &all);
    // The browser's menu takes the key's up: nobody will tell that it is off.
    menu(&s, "#lg-log", false);
    all.push_str(" off");
    wait_log(&s, "lg", &all);
    up(&s, "l");
    down(&s, "l");
    all.push_str(" start");
    wait_log(&s, "lg", &all);
    menu(&s, "#lg-log", false);
    all.push_str(" release off");
    wait_log(&s, "lg", &all);
    repeat(&s, "l");
    up(&s, "l");
    stays(&s, "lg", &all, 1000);
    // Where the page has a menu of its own there, the up still comes.
    down(&s, "l");
    all.push_str(" start");
    wait_log(&s, "lg", &all);
    menu(&s, "#lg-log", true);
    all.push_str(" release");
    wait_log(&s, "lg", &all);
    stays(&s, "lg", &all, 1000);
    up(&s, "l");
    all.push_str(" off");
    wait_log(&s, "lg", &all);
    // A finger that is still down is not off because a menu opened elsewhere.
    let at = press(&s, "#lg");
    all.push_str(" start");
    wait_log(&s, "lg", &all);
    menu(&s, "#lg-log", false);
    all.push_str(" release");
    wait_log(&s, "lg", &all);
    stays(&s, "lg", &all, 1000);
    lift(&s, at);
    all.push_str(" off");
    wait_log(&s, "lg", &all);
    s.assert_clean();
}

/// A hold by the finger acts on what a person can see: a button that was hidden or shut off without
/// moving does not act. A finger: a mouse is told that it left the button that went.
#[test]
fn a_button_that_went_out_of_reach_under_the_finger_does_not_act() {
    let s = open();
    let mut all = String::new();
    for (away, back) in [
        ("style.visibility = 'hidden'", "style.visibility = ''"),
        ("inert = true", "inert = false"),
    ] {
        let at = s.middle("#lg");
        s.touch(0, &[at]);
        all.push_str(" start");
        wait_log(&s, "lg", all.trim());
        let set = |what: &str| format!("document.querySelector('#lg').parentElement.{what}");
        run(&s, &set(away));
        all.push_str(" release");
        wait_log(&s, "lg", all.trim());
        s.touch(1, &[]);
        all.push_str(" off");
        wait_log(&s, "lg", all.trim());
        run(&s, &set(back));
        s.sleep_ms(100);
    }
    s.assert_clean();
}

/// A button in a closed fold has a size in the browser and nobody sees it: its key is for the one that
/// is seen.
#[test]
fn a_button_in_a_closed_fold_takes_no_key() {
    let s = open();
    s.hold_key("j", 800);
    wait_log(&s, "fs", "start hold off");
    assert_eq!(log(&s, "fd"), "");
    // Open, it is the first of the two.
    s.click("[data-state='folded'] summary");
    s.sleep_ms(400);
    s.hold_key("j", 800);
    wait_log(&s, "fd", "start hold off");
    assert_eq!(log(&s, "fs"), "start hold off");
    s.assert_clean();
}

/// The `close` event of a dialog comes a task after its closing: a sheet that was opened again in
/// between stays open.
#[test]
fn a_sheet_opened_again_before_its_close_event_stays() {
    let s = open();
    open_one(&s, "open-sheet");
    // What Escape does, and the program opening it in the same task, before the event.
    run(
        &s,
        "document.querySelector('dialog[open]').close(); \
         document.getElementById('open-sheet').click()",
    );
    s.sleep_ms(300);
    assert_eq!(s.count("dialog[open]"), 1, "closed by the late event");
    // And it closes as before.
    s.press("Escape");
    dialogs(&s, 0);
    open_one(&s, "open-sheet");
    s.press("Escape");
    dialogs(&s, 0);
    s.assert_clean();
}

#[test]
fn the_window_the_tab_and_the_key_end_it_under_a_sheet_too() {
    let s = open();
    open_one(&s, "open-upper");
    let mut all = String::new();
    for way in [WINDOW_BLUR, TAB_HIDDEN] {
        down(&s, "r");
        all.push_str(" start");
        wait_log(&s, "kr", all.trim());
        run(&s, way);
        all.push_str(" release off");
        wait_log(&s, "kr", all.trim());
        up(&s, "r");
        run(&s, "window.dispatchEvent(new FocusEvent('focus'))");
    }
    down(&s, "r");
    all.push_str(" start");
    wait_log(&s, "kr", all.trim());
    s.sleep_ms(200);
    up(&s, "r");
    all.push_str(" release off");
    wait_log(&s, "kr", all.trim());
    stays(&s, "kr", all.trim(), PAST);
    dialogs(&s, 1);
    s.assert_clean();
}

#[test]
fn the_reach_over_sheets() {
    let s = open();
    let are = |s: &Session, page: bool, over: bool| {
        wait_text(s, "reach", &page.to_string());
        wait_text(s, "reach-over", &over.to_string());
    };
    are(&s, true, true);
    open_one(&s, "open-sheet");
    are(&s, false, true);
    open_one(&s, "open-own");
    are(&s, false, false);
    by_page(&s, "shut-own");
    are(&s, false, true);
    by_page(&s, "shut-sheet");
    are(&s, true, true);
    run(&s, WINDOW_BLUR);
    are(&s, false, false);
    run(&s, "window.dispatchEvent(new FocusEvent('focus'))");
    are(&s, true, true);
    s.assert_clean();
}

// ---- the invariant -----------------------------------------------------------------------------

/// Three hundred things in any order (a fixed one per seed): whatever happens, the page hears a start,
/// one end and one letting go, in this order, before it hears the next start.
#[test]
fn every_press_is_start_end_off_in_this_order() {
    let mut s = Session::new();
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
                b.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, isPrimary: id !== 2,
                    pointerId: id, pointerType: id === 3 ? 'mouse' : 'touch', button: 0,
                    buttons: type === 'pointerup' ? 0 : 1,
                    clientX: r.left + r.width / 2 + dx, clientY: r.top + r.height / 2 }));
            };
            const key = (type, key, code, repeat = false) => (document.activeElement || document.body).dispatchEvent(
                new KeyboardEvent(type, { bubbles: true, cancelable: true, key, code, repeat }));
            const menu = on => on?.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }));
            let calm = 0;
            const held = () => { key('keyup', 'q', 'KeyQ'); key('keydown', 'q', 'KeyQ'); calm = 280; };
            const deeds = [
                () => pointer('pointerdown', 1, 0), () => pointer('pointerdown', 1, 0),
                () => pointer('pointerdown', 3, 0), () => pointer('pointerup', 3, 0),
                () => pointer('pointerup', 1, 0), () => pointer('pointercancel', 1, 0),
                () => pointer('pointermove', 1, 900), () => pointer('pointerdown', 2, 0),
                () => key('keydown', 'q', 'KeyQ'), () => key('keydown', 'q', 'KeyQ'),
                () => key('keydown', 'q', 'KeyQ', true), () => key('keyup', 'q', 'KeyQ'),
                () => key('keydown', 'Escape', 'Escape'),
                () => at('any')?.focus(), () => key('keydown', 'Enter', 'Enter'), () => key('keyup', 'Enter', 'Enter'),
                () => at('any')?.blur(), () => dispatchEvent(new FocusEvent('blur')),
                () => at('any')?.click(),
                () => document.querySelector('.hold dialog[open] .btn.primary')?.click(),
                () => document.querySelector('.hold dialog[open]')?.close(),
                () => at('any-disabled').click(), () => at('any-shown').click(), () => at('any-asks').click(),
                () => scrollBy(0, pick(2) ? 30 : -30),
                () => at('any')?.disabled && at('any-disabled').click(),
                () => at('any')?.disabled && at('any-disabled').click(),
                () => at('any') || at('any-shown').click(), () => at('any') || at('any-shown').click(),
                () => at('any') || at('any-shown').click(),
                () => at('any-end').click(), () => { key('keydown', 'q', 'KeyQ'); at('any-end').click(); },
                () => at('any-old').click(),
                () => at('any-sheet').click(), () => at('any-sheet').click(),
                () => at('own').open ? at('own').close() : at('own').showModal(),
                () => at('own').open && at('own').close(), () => at('own').open && at('own').close(),
                () => menu(document.body), () => menu(at('any')),
                held, held, held, held, held, held,
            ];
            let left = 300;
            const step = () => {
                if (left-- === 0) { window.__done = true; return; }
                calm = 0;
                deeds[pick(deeds.length)]();
                setTimeout(step, calm || (pick(4) === 0 ? 230 : pick(30)));
            };
            step();
            return true;
        })()"#;
        let _: bool = s.eval(&script.replace("SEED", &seed.to_string()));
        s.wait_until("window.__done === true", 120_000);
        // What is still open ends with the button.
        run(
            &s,
            "document.getElementById('any') && document.getElementById('any-shown').click()",
        );
        s.sleep_ms(400);
        let all = log(&s, "any");
        let told: Vec<&str> = all.split_whitespace().collect();
        assert!(told.len() >= 45, "enough happened with {seed}: {all}");
        assert_eq!(told.len() % 3, 0, "seed {seed}: {all}");
        for press in told.chunks(3) {
            assert!(
                press[0] == "start" && matches!(press[1], "hold" | "release") && press[2] == "off",
                "seed {seed}: {press:?} in {all}"
            );
        }
        let ended = s.text("#any-ended");
        println!("seed {seed}: {} presses, ended {ended}", told.len() / 3);
        assert!(told.contains(&"hold"), "seed {seed}: none acted");
        assert!(ended.contains("true"), "seed {seed}: none was ended");
        s.assert_clean();
    }
}

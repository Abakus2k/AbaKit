//! 0.13.0: the head of a screen (`PageHead`), the app frame's offline line and its start, in headless
//! Chrome under the production CSP. The pages are `pages/v0130_head.rs` of the gallery and the maud
//! gallery's `/maud/v0130-head`.

use aba_browser_tests::{Session, View, js_string};

const HEADS: &str = "/widgets/page-head";
const FRAME: &str = "/flows/app-frame-head";
const MAUD: &str = "/maud/v0130-head";

/// Forces the widest system fonts there are (a Linux desktop's DejaVu Sans, else Verdana).
const WIDE_FONT: &str = "(() => { const css = new CSSStyleSheet(); \
     css.replaceSync('* { font-family: \"DejaVu Sans\", Verdana, sans-serif !important; }'); \
     document.adoptedStyleSheets = [...document.adoptedStyleSheets, css]; return true; })()";

fn at(state: &str, rest: &str) -> String {
    format!("[data-state='{state}'] {rest}")
}

/// Left, top, right and bottom of an element, in the window.
fn edges(s: &Session, selector: &str) -> [f64; 4] {
    s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); \
         return [r.left, r.top, r.right, r.bottom]; }})()",
        js_string(selector)
    ))
}

/// Clicks from a script: nothing scrolls and the focus stays where it is.
fn press(s: &Session, id: &str) {
    let _: bool = s.eval(&format!("(document.getElementById('{id}').click(), true)"));
}

/// Tells the page's demo something (`v0130_head.rs` of the gallery listens on the window).
fn tell(s: &Session, event: &str) {
    let _: bool = s.eval(&format!(
        "(window.dispatchEvent(new Event({})), true)",
        js_string(event)
    ));
    s.sleep_ms(80);
}

/// From now on, at every frame: the boxes of everything `selector` finds, as `watch()` of
/// v0100_live.rs.
fn watch(s: &Session, selector: &str) {
    let _: bool = s.eval(&format!(
        "(() => {{ const w = window.__watch = {{ seen: new Set(), on: true, frames: 0 }}; \
         const read = () => {{ if (!w.on) return; w.frames++; \
           w.seen.add(JSON.stringify([...document.querySelectorAll({})].map(e => {{ \
             const r = e.getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map(n => Math.round(n * 10)); }}))); \
           requestAnimationFrame(read); }}; \
         read(); return true; }})()",
        js_string(selector)
    ));
}

/// The layouts [`watch`] saw; it ends.
fn watched(s: &Session) -> Vec<String> {
    let (frames, seen): (u32, Vec<String>) = s.eval(
        "(() => { const w = window.__watch; w.on = false; return [w.frames, [...w.seen]]; })()",
    );
    assert!(frames > 3, "only {frames} frames were read");
    seen
}

/// Notes every text the offline line's region gets from now on.
fn listen(s: &Session) {
    let _: bool = s.eval(
        "(() => { const note = document.querySelector('.offline-note'); window.__region = note; \
         const said = window.__said = []; \
         new MutationObserver(() => { const t = note.textContent.trim(); if (t) said.push(t); }) \
           .observe(note, { childList: true, characterData: true, subtree: true }); return true; })()",
    );
}

fn said(s: &Session) -> Vec<String> {
    s.eval("window.__said")
}

#[test]
fn the_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page(HEADS);
    s.check_page(FRAME);
}

#[test]
fn the_maud_page_is_clean_and_looks_the_same() {
    let mut s = Session::new();
    for view in View::all() {
        s.open_page(MAUD, view);
        s.assert_clean();
        s.assert_no_overflow();
        s.screenshot(&format!("maud-head-{}", view.slug()));
        parts_in_place(&s, view.width);
    }
}

/// Every row of pixels of the 44 px of the link at `selector` presses it, not what stands below.
fn pressed_in_its_whole_height(s: &Session, selector: &str) {
    let missed: Vec<f64> = s.eval(&format!(
        "(() => {{ const link = document.querySelector({}); link.scrollIntoView({{ block: 'center' }}); \
         const r = link.getBoundingClientRect(); const out = []; \
         for (let y = Math.ceil(r.top); y < Math.floor(r.bottom); y++) {{ \
           const hit = document.elementFromPoint(r.left + 20, y + 0.5); \
           if (!hit || hit.closest('a') !== link) out.push(y - r.top); }} \
         return out; }})()",
        js_string(selector)
    ));
    assert!(
        missed.is_empty(),
        "rows of {selector} not pressed: {missed:?}"
    );
}

/// Where the parts of a head stand at `width`, on the gallery's page and the maud one.
fn parts_in_place(s: &Session, width: u32) {
    // The way back: over the title, its arrow at the title's left edge, 44 px high.
    let back = edges(s, &at("full", ".page-head-back"));
    let arrow = edges(s, &at("full", ".page-head-back .icon path"));
    let title = edges(s, &at("full", "h1"));
    assert!((arrow[0] - title[0]).abs() < 1.0, "{arrow:?} {title:?}");
    assert!(arrow[3] <= title[1] + 0.6, "{arrow:?} {title:?}");
    assert!(back[3] - back[1] >= 44.0, "{back:?}");
    // A long name is one line that ends in an ellipsis.
    let long = edges(s, &at("long", ".page-head-back"));
    assert!((long[3] - long[1] - 44.0).abs() < 0.6, "{long:?}");
    assert!(long[2] <= edges(s, &at("long", ".page-head"))[2] + 0.6);
    if width < 480 {
        let cut: bool = s.eval(&format!(
            "(() => {{ const e = document.querySelector({}); return e.scrollWidth > e.clientWidth; }})()",
            js_string(&at("long", ".page-head-back span"))
        ));
        assert!(cut, "the long name is cut at {width}");
    }
    // The actions: in the same place for a title of one word and of twelve.
    let short = edges(s, &at("full", ".page-head-actions .btn"));
    let twelve = edges(s, &at("long", ".page-head-actions .btn"));
    let long_title = edges(s, &at("long", "h1"));
    assert_eq!(short[0], twelve[0], "the same column at {width}");
    if width < 480 {
        assert!(short[1] >= title[3] - 0.6, "below: {short:?} {title:?}");
        assert!((short[0] - title[0]).abs() < 0.6, "{short:?} {title:?}");
        assert!(twelve[1] >= long_title[3] - 0.6);
    } else {
        assert!(short[0] >= title[2], "right of it: {short:?} {title:?}");
        assert!(
            (short[1] - title[1]).abs() < 0.6,
            "its first line: {short:?} {title:?}"
        );
        assert!((twelve[1] - long_title[1]).abs() < 0.6);
    }
    // The icon buttons are right of the title at every width.
    let icons = edges(s, &at("beside", ".page-head-actions"));
    let beside = edges(s, &at("beside", "h1"));
    assert!(
        icons[0] >= beside[2] && (icons[1] - beside[1]).abs() < 0.6,
        "{icons:?} {beside:?} at {width}"
    );
    // A title that is only heard takes no room.
    let hidden = edges(s, &at("hidden", ".page-head"));
    assert_eq!(hidden[1], hidden[3], "{hidden:?}");
    assert_eq!(s.count(&at("hidden", "h1")), 1);
    // Last, as it scrolls the window.
    pressed_in_its_whole_height(s, &at("full", ".page-head-back"));
}

#[test]
fn every_part_stands_in_its_place_at_every_width() {
    let mut s = Session::new();
    for width in [320, 390, 479, 480, 700, 1280] {
        for wide in [false, true] {
            s.open(HEADS, View::new(width).lang("en"));
            if wide {
                let _: bool = s.eval(WIDE_FONT);
            }
            parts_in_place(&s, width);
            let short = edges(&s, &at("beside", ".page-head-actions .icon-btn"));
            let long = edges(&s, &at("beside-long", ".page-head-actions .icon-btn"));
            assert_eq!(short[0], long[0], "the icons' column at {width}");
            let title = edges(&s, &at("beside-long", "h1"));
            assert!(long[0] >= title[2] && (long[1] - title[1]).abs() < 0.6);
            s.assert_no_overflow();
        }
    }
    s.open(HEADS, View::small_phone().lang("en"));
    s.assert_ax("link", "Back to Recipes");
    s.assert_ax("heading", "Live");
    s.open(HEADS, View::small_phone().lang("de"));
    s.assert_ax("link", "Zurück zu Recipes");
}

#[test]
fn nothing_moves_when_the_title_the_line_and_an_action_come() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::phone(), View::desktop()] {
        for wide in [false, true] {
            s.open(HEADS, view.lang("en"));
            if wide {
                let _: bool = s.eval(WIDE_FONT);
                s.sleep_ms(100);
            }
            watch(
                &s,
                "[data-state='later'] .page-head, [data-state='later'] .page-head-back, \
                 [data-state='later'] .page-head-line, #after-head",
            );
            for id in [
                "head-title",
                "head-sub",
                "head-action",
                "head-action",
                "head-action",
            ] {
                press(&s, id);
                s.sleep_ms(80);
            }
            let seen = watched(&s);
            assert_eq!(s.text(&at("later", "h1")), "Pancakes");
            assert_eq!(s.text(&at("later", ".sub")), "Four people");
            assert_eq!(s.count(&at("later", ".page-head-actions .btn")), 1);
            assert_eq!(seen.len(), 1, "moved at {}: {seen:#?}", view.width);
        }
    }
}

/// A title that fills its line: the button that comes later takes its place without wrapping it.
#[test]
fn an_action_that_comes_later_does_not_wrap_a_long_title_anew() {
    let mut s = Session::new();
    for width in [480, 624, 700, 1280] {
        for wide in [false, true] {
            s.open(HEADS, View::new(width).lang("en"));
            if wide {
                let _: bool = s.eval(WIDE_FONT);
            }
            press(&s, "head-title");
            s.sleep_ms(80);
            // As many words as fit the whole head on one line, or nearly.
            let _: bool = s.eval(
                "(() => { const h = document.querySelector(\"[data-state='later'] h1\"); \
                 const line = h.parentElement.clientWidth; const probe = document.createElement('span'); \
                 probe.style.whiteSpace = 'nowrap'; h.textContent = ''; h.append(probe); \
                 let text = 'Pancakes'; probe.textContent = text; \
                 while (probe.getBoundingClientRect().width < line - 100) { text += ' and more'; probe.textContent = text; } \
                 h.textContent = text; return true; })()",
            );
            s.sleep_ms(80);
            watch(
                &s,
                "[data-state='later'] .page-head, [data-state='later'] h1, #after-head",
            );
            for _ in 0..3 {
                press(&s, "head-action");
                s.sleep_ms(80);
            }
            let seen = watched(&s);
            assert_eq!(s.count(&at("later", ".page-head-actions .btn")), 1);
            assert_eq!(seen.len(), 1, "moved at {width} (wide {wide}): {seen:#?}");
            s.assert_no_overflow();
        }
    }
}

#[test]
fn the_way_back_leads_to_the_parent_and_the_focus_goes_to_main() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::phone(), View::desktop()] {
        s.open(&format!("{FRAME}?at=recipe"), view.lang("en"));
        assert_eq!(s.text("h1"), "Pancakes");
        s.assert_ax("link", "Back to Recipes");
        s.click(".page-head-back");
        s.wait_until(
            "document.querySelector('h1').textContent === 'Recipes'",
            3_000,
        );
        s.sleep_ms(100);
        assert_eq!(s.focused().id, "main");
        assert!(!s.exists(".page-head-back"));
        // The same with the keyboard, after a way there.
        s.click("#to-recipe");
        s.wait_for(".page-head-back", 3_000);
        s.focus(".page-head-back");
        s.press("Enter");
        s.wait_until("!document.querySelector('.page-head-back')", 3_000);
        s.sleep_ms(100);
        assert_eq!(s.focused().id, "main");
        s.assert_clean();
    }
}

#[test]
fn the_offline_line_moves_nothing_and_is_said_once() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::phone(), View::desktop()] {
        for wide in [false, true] {
            s.open(&format!("{FRAME}?at=recipe"), view.lang("en"));
            if wide {
                let _: bool = s.eval(WIDE_FONT);
                s.sleep_ms(100);
            }
            let slot = edges(&s, ".frame-note");
            assert!((slot[3] - slot[1] - 44.0).abs() < 0.01, "{slot:?}");
            // Under the line's room the way back is pressed in its whole height.
            pressed_in_its_whole_height(&s, ".page-head-back");
            let _: bool = s.eval("(scrollTo(0, 0), true)");
            assert!((slot[1] - edges(&s, "main")[1]).abs() < 0.01, "{slot:?}");
            listen(&s);
            watch(&s, "main > *, .page > *, .page-head > *");
            s.offline(true);
            s.wait_for(".offline-note .icon-btn", 3_000);
            s.sleep_ms(200);
            s.offline(false);
            s.wait_until("!document.querySelector('.offline-note .icon-btn')", 3_000);
            s.sleep_ms(200);
            let seen = watched(&s);
            assert_eq!(seen.len(), 1, "moved at {}: {seen:#?}", view.width);
            assert_eq!(said(&s), ["You are offline.", "You are online again."]);
            s.assert_no_overflow();
            // (A shot sets the window's size again, so not while the boxes are read.)
            s.offline(true);
            s.wait_for(".offline-note .icon-btn", 3_000);
            s.screenshot(&format!("offline-{}-{wide}", view.width));
            s.offline(false);
        }
    }
}

#[test]
fn the_offline_line_is_heard_once_and_a_navigation_repeats_nothing() {
    let mut s = Session::new();
    s.open(FRAME, View::phone().lang("en"));
    // On the first paint the region is there and empty, and no press lands on it.
    assert_eq!(s.ax_of(".offline-note").role, "status");
    assert_eq!(s.text(".offline-note"), "");
    let under: String = s.eval("document.elementFromPoint(195, 20).className");
    assert!(!under.contains("note"), "{under}");
    listen(&s);
    s.offline(true);
    s.wait_for(".offline-note .icon-btn", 3_000);
    assert_eq!(
        s.attr(".offline-note span", "title").as_deref(),
        Some("You are offline.")
    );
    // The server does not answer either: that is no second line. Nor is a navigation.
    tell(&s, "demo-server");
    s.click("#to-recipe");
    s.wait_for(".page-head-back", 3_000);
    s.click(".page-head-back");
    s.wait_until("!document.querySelector('.page-head-back')", 3_000);
    assert_eq!(said(&s), ["You are offline."]);
    // "Try now" loads; the return loads once more, by itself, and once only.
    assert_eq!(s.text("#loads"), "0");
    s.click(".offline-note .icon-btn");
    assert_eq!(s.text("#loads"), "1");
    s.offline(false);
    s.wait_until(
        "document.getElementById('loads').textContent === '2'",
        3_000,
    );
    s.sleep_ms(200);
    // The server is still gone: the line stays until the app says it is back.
    assert_eq!(said(&s), ["You are offline."]);
    // The button has the focus since the press: it goes to main, not to the body.
    s.focus(".offline-note .icon-btn");
    tell(&s, "demo-server");
    assert_eq!(s.focused().id, "main");
    assert_eq!(said(&s), ["You are offline.", "You are online again."]);
    s.click("#to-recipe");
    s.wait_for(".page-head-back", 3_000);
    // The words for the return go after five seconds.
    s.wait_until("window.__region.textContent === ''", 7_000);
    assert_eq!(said(&s), ["You are offline.", "You are online again."]);
    let same: bool = s.eval("window.__region === document.querySelector('.offline-note')");
    assert!(same, "the region stayed through the navigations");
    assert_eq!(s.text("#loads"), "2");
    // An online event without an offline time is no return.
    tell(&s, "online");
    assert_eq!(s.text("#loads"), "2");
    // (The browser asks for its icon while it is offline.)
    s.assert_clean_except_loads(&["/favicon.ico"]);
}

#[test]
fn a_full_screen_view_has_no_offline_line_and_gets_it_back() {
    let mut s = Session::new();
    s.open(FRAME, View::phone().lang("en"));
    tell(&s, "demo-full");
    assert!(!s.exists(".frame-note"));
    let padding: String = s.eval("getComputedStyle(document.querySelector('main')).paddingTop");
    assert_eq!(padding, "16px");
    // The return still loads again, once.
    s.offline(true);
    s.wait_until("navigator.onLine === false", 3_000);
    assert!(!s.exists(".offline-note"));
    s.offline(false);
    s.wait_until(
        "document.getElementById('loads').textContent === '1'",
        3_000,
    );
    tell(&s, "demo-full");
    assert_eq!(s.count("main > .frame-note:first-child"), 1);
    // Leaving it while offline shows the line at once.
    tell(&s, "demo-full");
    tell(&s, "demo-server");
    tell(&s, "demo-full");
    assert_eq!(s.text(".offline-note"), "You are offline.");
    s.assert_clean_except_loads(&["/favicon.ico"]);
}

#[test]
fn the_offline_line_holds_in_forced_colours_and_with_long_words() {
    let mut s = Session::new();
    s.open(FRAME, View::small_phone().lang("de"));
    let _: bool = s.eval("(document.documentElement.classList.add('legible'), true)");
    let _: bool = s.eval(WIDE_FONT);
    s.forced_colors(true);
    s.offline(true);
    s.wait_for(".offline-note .icon-btn", 3_000);
    // A text of the app's that does not fit is cut on its one line.
    let _: bool = s.eval(
        "(document.querySelector('.offline-note span').textContent = 'Offline. '.repeat(12), true)",
    );
    let line = edges(&s, ".offline-note span");
    let button = edges(&s, ".offline-note .icon-btn");
    let note = edges(&s, ".offline-note");
    assert!((note[3] - note[1] - 44.0).abs() < 0.01);
    assert!(line[3] - line[1] < 40.0, "{line:?}");
    assert!(
        line[2] <= button[0] && button[2] <= note[2] + 0.6,
        "{line:?} {button:?}"
    );
    assert!(button[2] - button[0] >= 44.0 && button[3] - button[1] >= 44.0);
    let edge: String = s.eval(
        "getComputedStyle(document.querySelector('.offline-note'), '::before').borderTopStyle",
    );
    assert_eq!(edge, "solid");
    s.screenshot("offline-forced");
    s.forced_colors(false);
    s.assert_no_overflow();
}

/// The start markup of the README, put into the body before the bundle runs.
const START: &str = "new MutationObserver((_, o) => { if (!document.body) return; o.disconnect(); \
     const d = document.createElement('div'); d.id = 'aba-start'; d.className = 'frame-start'; \
     d.setAttribute('role', 'status'); \
     d.innerHTML = '<span class=\"spinner\" aria-hidden=\"true\"></span><span>Loading …</span>'; \
     document.body.append(d); window.__started = true; }).observe(document, { childList: true, subtree: true });";

#[test]
fn the_start_goes_with_the_mount_and_the_children_come_once() {
    let mut s = Session::new();
    s.add_init_script(START);
    s.open(&format!("{FRAME}?wait=1"), View::phone().lang("en"));
    assert!(s.eval::<bool>("window.__started === true"));
    s.wait_until("!document.getElementById('aba-start')", 3_000);
    // Not ready: the spinner in place of the pages, and a navigation that works.
    assert_eq!(s.text("main .loading"), "Loading …");
    assert!(!s.exists("h1") && !s.exists("#built"));
    s.click(".nav-link[href$='week']");
    s.wait_until(
        "document.querySelector('.nav-link[href$=\"week\"]').getAttribute('aria-current') === 'page'",
        3_000,
    );
    assert!(s.exists("main .loading"));
    // Ready: the pages, built once.
    tell(&s, "demo-ready");
    assert!(!s.exists("main .loading"));
    assert_eq!(s.text("#built"), "1");
    let _: bool = s.eval("(window.__page = document.querySelector('.page'), true)");
    // A second false changes nothing, nor does another true.
    for event in ["demo-unready", "demo-ready", "demo-unready"] {
        tell(&s, event);
        assert!(!s.exists("main .loading"), "{event}");
    }
    assert_eq!(s.text("#built"), "1");
    assert!(s.eval::<bool>("window.__page === document.querySelector('.page')"));
    // The pages live: they follow the path.
    s.click("#to-recipe");
    s.wait_for(".page-head-back", 3_000);
    s.assert_clean();
}

#[test]
fn the_start_shows_after_a_moment_in_the_middle_of_the_window() {
    let mut s = Session::new();
    for reduced in [false, true] {
        s.open(HEADS, View::phone().lang("en"));
        s.reduced_motion(reduced);
        // Read in the page, at the moments themselves.
        let _: bool = s.eval(
            "(() => { const d = document.createElement('div'); d.id = 'aba-start'; d.className = 'frame-start'; \
             d.innerHTML = '<span class=\"spinner\" aria-hidden=\"true\"></span><span>Loading …</span>'; \
             document.body.append(d); const seen = window.__seen = []; const t0 = performance.now(); \
             const read = () => { const t = performance.now() - t0; seen.push([t, +getComputedStyle(d).opacity]); \
               if (t < 900) requestAnimationFrame(read); }; read(); return true; })()",
        );
        s.wait_until("window.__seen.at(-1)[0] >= 900", 5_000);
        let seen: Vec<(f64, f64)> = s.eval("window.__seen");
        assert!(
            seen.iter()
                .filter(|(t, _)| *t < 280.0)
                .all(|(_, o)| *o == 0.0),
            "{seen:?}"
        );
        assert_eq!(seen.last().unwrap().1, 1.0, "reduced {reduced}");
        if reduced {
            assert!(seen.iter().all(|(_, o)| *o == 0.0 || *o == 1.0), "{seen:?}");
        }
        let [left, top, right, bottom] = edges(&s, "#aba-start");
        assert_eq!([left, top, right, bottom], [0.0, 0.0, 390.0, 800.0]);
        let spinner = edges(&s, "#aba-start .spinner");
        assert!((spinner[1] + spinner[3] - 800.0).abs() < 2.0, "{spinner:?}");
    }
}

//! 0.13.0: a page exactly one screen high that keeps the bar (`AppFrame one_screen`), in headless
//! Chrome under the production CSP. The page is `pages/v0130_one_screen.rs` of the gallery: a strip,
//! five entries with icons, a grid of values as high as its room; its query says what else is there.

use aba_browser_tests::{Session, View, js_string};
use chromiumoxide::cdp::browser_protocol::emulation::SetDeviceMetricsOverrideParams;

const WIDE_FONT: &str = "(() => { const css = new CSSStyleSheet(); \
     css.replaceSync('* { font-family: \"DejaVu Sans\", Verdana, sans-serif !important; }'); \
     document.adoptedStyleSheets = [...document.adoptedStyleSheets, css]; return true; })()";

fn page(with: &str) -> String {
    format!("/flows/app-frame-one-screen?with={with}")
}

fn phones() -> [View; 3] {
    [
        View::new(390).height(780),
        View::new(412).height(780),
        View::new(320).height(640),
    ]
}

fn open(s: &mut Session, with: &str, view: View) {
    s.open(&page(with), view.lang("en"));
    s.sleep_ms(150);
}

fn legible(s: &Session) {
    let _: bool = s.eval("(document.documentElement.classList.add('legible'), true)");
    s.sleep_ms(150);
}

/// Left, top, right and bottom of an element, in the window.
fn edges(s: &Session, selector: &str) -> [f64; 4] {
    s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); \
         return [r.left, r.top, r.right, r.bottom]; }})()",
        js_string(selector)
    ))
}

/// The window's height without a new page.
fn window_height(s: &Session, width: u32, height: u32) {
    let size = SetDeviceMetricsOverrideParams::new(i64::from(width), i64::from(height), 1.0, true);
    s.block_on(s.page().execute(size)).expect("the viewport");
    s.wait_until(&format!("innerHeight === {height}"), 3_000);
    s.sleep_ms(100);
}

/// What is wrong with the three sums: the document does not scroll, the bar ends at the window's
/// end, `main` begins where the strip ends and ends where the bar begins, nothing goes sideways.
fn wrong(s: &Session) -> Vec<String> {
    s.eval(
        "(() => { const out = []; const near = (a, b, what) => { if (Math.abs(a - b) > 1) out.push(`${what}: ${a} ${b}`); }; \
         const box = q => document.querySelector(q).getBoundingClientRect(); \
         const root = document.documentElement; \
         if (root.scrollHeight !== innerHeight) out.push(`document ${root.scrollHeight} in ${innerHeight}`); \
         scrollTo(0, 500); if (scrollY !== 0) out.push(`scrolled to ${scrollY}`); scrollTo(0, 0); \
         const nav = box('.nav'), main = box('main'), strip = box('.shell-strip'); \
         near(nav.bottom, innerHeight, 'the bar ends'); if (nav.top < 0 || nav.height < 60) out.push('the bar is cut'); \
         near(strip.top, 0, 'the strip'); near(main.top, strip.bottom, 'main begins'); near(main.bottom, nav.top, 'main ends'); \
         if (root.scrollWidth > innerWidth) out.push('sideways'); \
         const m = document.querySelector('main'); if (m.scrollWidth > m.clientWidth) out.push('main sideways'); \
         return out; })()",
    )
}

#[track_caller]
fn assert_sums(s: &Session, told: &str) {
    let wrong = wrong(s);
    assert!(wrong.is_empty(), "{told}: {wrong:#?}");
}

fn main_scrolls(s: &Session) -> bool {
    s.eval("(() => { const m = document.querySelector('main'); return m.scrollHeight > m.clientHeight; })()")
}

/// A finger that goes up by 300 px in the middle of the page: real touch input.
fn swipe_up(s: &Session) {
    s.touch(0, &[(180.0, 450.0)]);
    for step in 1..=10 {
        s.touch(1, &[(180.0, 450.0 - 30.0 * f64::from(step))]);
        s.sleep_ms(16);
    }
    s.touch(1, &[]);
    s.sleep_ms(300);
}

#[test]
fn the_page_is_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page("/flows/app-frame-one-screen");
}

#[test]
fn strip_page_and_bar_share_one_screen() {
    let mut s = Session::new();
    for view in phones() {
        for (big, wide) in [(false, false), (true, false), (false, true), (true, true)] {
            open(&mut s, "", view);
            if big {
                legible(&s);
            }
            if wide {
                let _: bool = s.eval(WIDE_FONT);
                s.sleep_ms(150);
            }
            let told = format!("{}x{} legible {big} wide {wide}", view.width, view.height);
            assert_sums(&s, &told);
            swipe_up(&s);
            let moved: f64 = s.eval("scrollY");
            assert_eq!(moved, 0.0, "{told}");
            assert_sums(&s, &told);
            if view.width >= 390 && !big {
                assert!(!main_scrolls(&s), "{told}: main scrolls");
            }
            // The page is exactly as high as the room, and the grid in it as high as the page.
            if !main_scrolls(&s) {
                let main = edges(&s, "main");
                let content = edges(&s, ".page");
                let grid = edges(&s, ".v0130-grid");
                assert!((content[1] - main[1] - 16.0).abs() < 1.0, "{told}");
                assert!((main[3] - content[3] - 12.0).abs() < 1.0, "{told}");
                assert!((content[3] - grid[3]).abs() < 1.0, "{told}");
                assert!((content[2] - content[0] - f64::from(view.width - 32)).abs() < 1.0);
            }
            s.screenshot(&format!("one-{}-{big}-{wide}", view.width));
        }
    }
    s.assert_clean();
}

/// The control: without the prop the same page fails the sums (the bar lies over the page's end).
#[test]
fn without_the_prop_the_same_page_is_not_one_screen() {
    let mut s = Session::new();
    for view in phones() {
        open(&mut s, "off", view);
        let wrong = wrong(&s);
        assert!(
            wrong.iter().any(|w| w.starts_with("main ends")),
            "{wrong:?}"
        );
    }
}

#[test]
fn a_higher_page_scrolls_in_main_alone() {
    let mut s = Session::new();
    for view in phones() {
        for with in ["long", "long.note"] {
            open(&mut s, with, view);
            assert_sums(&s, with);
            assert!(main_scrolls(&s));
            let bar = edges(&s, ".nav");
            // A focused control at the end is in view, above the bar.
            s.focus("#last-link");
            s.sleep_ms(100);
            let link = edges(&s, "#last-link");
            assert!(link[1] > 0.0 && link[3] <= bar[1] + 0.5, "{link:?} {bar:?}");
            assert_eq!(edges(&s, ".nav"), bar);
            let top: f64 = s.eval("document.querySelector('main').scrollTop");
            assert!(top > 100.0);
            assert_sums(&s, with);
            // The end of the content is reached: 12 px stay under it.
            let _: bool = s.eval("(document.querySelector('main').scrollTo(0, 99999), true)");
            let content = edges(&s, ".page");
            assert!((bar[1] - content[3] - 12.0).abs() < 1.0, "{content:?}");
            // After a navigation main starts at its top.
            s.click("#last-link");
            s.wait_until("document.querySelector('main').scrollTop === 0", 3_000);
            assert_sums(&s, with);
        }
    }
    s.assert_clean();
}

#[test]
fn the_offline_line_counts_in_the_page_and_moves_nothing() {
    let mut s = Session::new();
    for view in phones() {
        open(&mut s, "note", view);
        assert_sums(&s, "online");
        let note = edges(&s, ".frame-note");
        let content = edges(&s, ".page");
        assert!((note[3] - note[1] - 44.0).abs() < 0.01, "{note:?}");
        assert!((content[1] - note[3]).abs() < 0.6, "{content:?} {note:?}");
        assert!((note[2] - note[0] - f64::from(view.width - 32)).abs() < 1.0);
        let everything = "['.shell-strip', 'main', '.frame-note', '.page', '.v0130-grid', '.nav'] \
             .map(q => { const r = document.querySelector(q).getBoundingClientRect(); return [r.left, r.top, r.width, r.height]; })";
        let _: bool = s.eval(&format!(
            "(() => {{ const w = window.__watch = {{ on: true, seen: new Set() }}; const read = () => {{ if (!w.on) return; \
             w.seen.add(JSON.stringify({everything})); requestAnimationFrame(read); }}; read(); return true; }})()"
        ));
        s.offline(true);
        s.wait_for(".offline-note .icon", 3_000);
        s.sleep_ms(150);
        assert_sums(&s, "offline");
        s.offline(false);
        s.wait_until("!document.querySelector('.offline-note .icon')", 3_000);
        s.sleep_ms(150);
        let seen: Vec<String> = s.eval("(window.__watch.on = false, [...window.__watch.seen])");
        assert_eq!(seen.len(), 1, "{seen:#?}");
        assert_sums(&s, "online again");
        s.offline(true);
        s.wait_for(".offline-note .icon", 3_000);
        s.screenshot(&format!("one-offline-{}", view.width));
        s.offline(false);
    }
}

#[test]
fn a_higher_strip_and_a_lower_window_keep_the_sums() {
    let mut s = Session::new();
    open(&mut s, "", View::new(390).height(780));
    let before = edges(&s, "main");
    let _: bool = s.eval(
        "(() => { const p = document.createElement('p'); p.textContent = 'The link is weak'; \
         document.querySelector('.shell-strip').append(p); return true; })()",
    );
    s.sleep_ms(150);
    let after = edges(&s, "main");
    assert!(after[1] > before[1] + 20.0 && after[3] == before[3]);
    assert_sums(&s, "a line more in the strip");
    window_height(&s, 390, 700);
    assert_sums(&s, "a lower window");
    window_height(&s, 390, 780);
    assert_sums(&s, "the window as before");
}

#[test]
fn what_stands_over_the_page_stands_over_the_bar() {
    let mut s = Session::new();
    for view in phones() {
        // The More list opens above the bar and can be pressed.
        open(&mut s, "more", view);
        assert_sums(&s, "more");
        s.click(".nav-more summary");
        s.wait_for(".nav-more-menu[open]", 3_000);
        let list = edges(&s, ".nav-more-list");
        let bar = edges(&s, ".nav");
        assert!(list[3] <= bar[1] && list[1] >= 0.0, "{list:?} {bar:?}");
        assert!(list[0] >= 0.0 && list[2] <= f64::from(view.width));
        assert_sums(&s, "more open");
        s.click(".nav-more-list a[href$='look']");
        s.wait_until("!document.querySelector('.nav-more-menu[open]')", 3_000);
        assert_eq!(
            s.attr(".nav-more-list a[href$='look']", "aria-current")
                .as_deref(),
            Some("page")
        );
        assert_eq!(s.focused().id, "main");
        // The discard bar ends 8 px above the bar, and a field's focus stays above it.
        open(&mut s, "long.editor", view);
        assert_sums(&s, "editor");
        let _: bool = s.eval("(document.querySelector('main').scrollTo(0, 99999), true)");
        let last = edges(&s, ".discard-bar");
        assert!(last[3] <= edges(&s, ".nav")[1], "{last:?}");
        s.focus(".editor input");
        s.sleep_ms(100);
        let field = edges(&s, ".editor input");
        let discard = edges(&s, ".discard-bar");
        assert!(field[3] <= discard[1] + 0.5, "{field:?} {discard:?}");
        // The floating button stands above the bar, and main's end clear of it.
        open(&mut s, "fab.long", view);
        assert_sums(&s, "fab");
        let button = edges(&s, ".fab");
        let bar = edges(&s, ".nav");
        assert!(button[3] <= bar[1], "{button:?} {bar:?}");
        let _: bool = s.eval("(document.querySelector('main').scrollTo(0, 99999), true)");
        assert!(
            edges(&s, "#last-link")[3] <= button[1],
            "the last line is clear"
        );
        // The page still fills the room above the button's.
        open(&mut s, "fab", view);
        assert_sums(&s, "fab and a page that fits");
        if !main_scrolls(&s) {
            let main = edges(&s, "main");
            assert!((main[3] - edges(&s, ".page")[3] - 92.0).abs() < 1.0);
        }
    }
    s.assert_clean();
}

/// A full-screen view's document does not scroll either, whatever is hidden far down its page.
#[test]
fn hidden_words_far_down_a_full_screen_view_move_nothing() {
    let mut s = Session::new();
    for view in phones() {
        open(&mut s, "long.full", view);
        let _: bool =
            s.eval("(document.querySelector('main .sr-only:last-of-type').scrollIntoView(), true)");
        s.sleep_ms(100);
        let (high, window, at): (f64, f64, f64) =
            s.eval("[document.documentElement.scrollHeight, innerHeight, scrollY]");
        assert_eq!((high, at), (window, 0.0), "at {}", view.width);
        assert!(main_scrolls(&s));
    }
    s.assert_clean();
}

/// A discard bar in a sheet of a one-screen page sticks 8 px above the sheet's end, not by main's.
#[test]
fn a_discard_bar_in_a_sheet_sticks_in_the_sheet() {
    let mut s = Session::new();
    for with in ["editor", "editor.fab"] {
        open(&mut s, with, View::new(390).height(780));
        let bottom: String = s.eval(
            "(() => { const d = document.createElement('dialog'); d.className = 'sheet'; \
             d.append(document.querySelector('.discard-bar').cloneNode(true)); \
             document.querySelector('main').append(d); \
             return getComputedStyle(d.querySelector('.discard-bar')).bottom; })()",
        );
        assert_eq!(bottom, "8px", "{with}");
    }
}

/// With a strip `main` stands one box deeper, and keeps the floating button's room there too.
#[test]
fn with_a_strip_the_page_keeps_the_floating_buttons_room() {
    let mut s = Session::new();
    for view in [View::new(390).height(780), View::new(1280).height(800)] {
        open(&mut s, "off.fab.long", view);
        let _: bool = s.eval("(scrollTo(0, 99999), true)");
        s.sleep_ms(100);
        // The last thing of the page that is seen stands above the button.
        let button = edges(&s, ".fab");
        let end = edges(&s, "main .page");
        assert!(end[3] <= button[1], "{end:?} {button:?} at {}", view.width);
    }
}

/// A sticky discard bar in the middle of a long form, alone and with a floating button over it.
#[test]
fn a_discard_bar_sticks_eight_px_above_the_end_of_main() {
    let mut s = Session::new();
    for with in ["editor", "editor.fab"] {
        open(&mut s, with, View::new(390).height(780));
        // A form higher than the screen, scrolled to its middle.
        let _: bool = s.eval(
            "(() => { const p = document.createElement(\x27div\x27); p.style.height = \x271500px\x27; \
             document.querySelector(\x27.editor\x27).prepend(p); document.querySelector(\x27main\x27).scrollTo(0, 500); return true; })()",
        );
        s.sleep_ms(150);
        let discard = edges(&s, ".discard-bar");
        let gap = edges(&s, ".nav")[1] - discard[3];
        assert!((gap - 8.0).abs() < 1.0, "{with}: {gap}");
        assert_sums(&s, with);
        if with == "editor.fab" {
            let button = edges(&s, ".fab");
            assert!(button[3] <= discard[1], "{button:?} {discard:?}");
        }
    }
}

#[test]
fn the_bar_stands_on_the_same_pixels_on_a_page_that_scrolls() {
    let mut s = Session::new();
    for view in phones() {
        open(&mut s, "", view);
        let tabs = "[...document.querySelectorAll('.nav, .nav-list > li > .nav-link')].map(e => { \
             const r = e.getBoundingClientRect(); return [r.left, r.top, r.width, r.height]; })";
        let one: Vec<[f64; 4]> = s.eval(tabs);
        assert!(s.exists(".shell.one-screen"));
        s.click(".nav-link[href$='log']");
        s.wait_until("!document.querySelector('.shell.one-screen')", 3_000);
        assert_eq!(s.eval::<Vec<[f64; 4]>>(tabs), one, "off at {}", view.width);
        s.click(".nav-link[href$='live']");
        s.wait_until("document.querySelector('.shell.one-screen')", 3_000);
        assert_eq!(s.eval::<Vec<[f64; 4]>>(tabs), one, "on at {}", view.width);
        assert_sums(&s, "back again");
    }
}

#[test]
fn other_windows_do_not_know_the_prop() {
    let mut s = Session::new();
    let boxes = "[...document.querySelectorAll('body *')].map(e => { \
         const r = e.getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map(n => Math.round(n * 10)); })";
    for view in [
        View::new(1280).height(800),
        View::new(780).height(390),
        View::new(900).height(800),
        View::new(390).height(479),
    ] {
        for with in ["", "long", "editor", "fab"] {
            open(&mut s, with, view);
            assert!(s.exists(".shell.one-screen"));
            let on: Vec<[f64; 4]> = s.eval(boxes);
            open(&mut s, &format!("{with}.off"), view);
            assert!(!s.exists(".shell.one-screen"));
            let off: Vec<[f64; 4]> = s.eval(boxes);
            assert!(on.len() > 60);
            assert_eq!(on, off, "{with} at {}x{}", view.width, view.height);
        }
    }
}

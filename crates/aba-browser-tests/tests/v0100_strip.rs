//! 0.10.0: the readout that fills its box, the compact one, and the status strip in the app frame,
//! in headless Chrome under the production CSP. The pages are in `pages/live.rs` of the gallery.

use aba_browser_tests::{Session, View, js_string};

const EN: View = View::phone().lang("en");
const STRIP: &str = "/flows/app-frame-strip";
const STRIP_FULL: &str = "/flows/app-frame-strip-full";

#[test]
fn the_frame_with_a_strip_is_clean_in_every_view() {
    // The palettes are v0100_live.rs's: `/data/readout` holds a strip too, and a frame shows the
    // person's own palette.
    let mut s = Session::new();
    s.check_page(STRIP);
    s.check_page(STRIP_FULL);
}

/// For each element `inner` finds, how far it sticks out of the box of its closest `outer`, in px
/// (0 when it is inside).
fn sticks_out(s: &Session, inner: &str, outer: &str) -> Vec<f64> {
    s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => {{ const r = e.getBoundingClientRect(); \
         const o = e.closest({}).getBoundingClientRect(); \
         return Math.max(0, o.left - r.left, r.right - o.right, o.top - r.top, r.bottom - o.bottom); }})",
        js_string(inner),
        js_string(outer)
    ))
}

#[test]
fn a_number_never_runs_out_of_its_readout() {
    let mut s = Session::new();
    let views = [View::small_phone(), View::phone(), View::desktop()];
    for (page, view) in views.map(|v| [(STRIP, v), ("/data/readout", v)]).concat() {
        s.open(page, view.lang("en"));
        for part in [".live-digits", ".live-unit", ".live-trend"] {
            let out = sticks_out(&s, part, ".readout");
            assert!(!out.is_empty() || part == ".live-trend", "{part}");
            assert!(
                out.iter().all(|px| *px < 0.5),
                "{part} of {page} at {}: {out:?}",
                view.width
            );
        }
    }
    // 150 px wide: the whole number, smaller than the 32 px it has where there is room.
    let size: f64 = s.eval(
        "parseFloat(getComputedStyle(document.querySelector('[data-narrow] .live-number')).fontSize)",
    );
    assert!((14.0..32.0).contains(&size), "{size}");
}

#[test]
fn a_readout_that_fills_its_box_is_read_from_across_the_room() {
    let mut s = Session::new();
    s.open("/data/readout", View::desktop().lang("en"));
    let at = "[data-state='readout-fill'] .readout.fill";
    let (height, digits): (f64, f64) = s.eval(&format!(
        "(() => {{ const r = document.querySelector({}); return [r.getBoundingClientRect().height, \
         parseFloat(getComputedStyle(r.querySelector('.live-number')).fontSize)]; }})()",
        js_string(at)
    ));
    assert!((height - 260.0).abs() < 1.0, "takes the box: {height}");
    // Digits about 0.7 of the font size: 1.5 cm is 57 px, so 82 px of font size.
    assert!(digits > 82.0, "{digits}");
}

#[test]
fn a_readout_that_fills_shows_its_number_in_every_box_and_both_twins() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::phone(), View::desktop()] {
        for page in ["/data/readout", "/maud/live"] {
            // The maud one stands in a box without a height of its own.
            if page.starts_with("/maud") {
                s.open_page(page, view.lang("en"));
            } else {
                s.open(page, view.lang("en"));
            }
            let sizes: Vec<(f64, f64)> = s.eval(
                "[...document.querySelectorAll('.readout.fill .live-digits')].map(e => { \
                 const r = e.getBoundingClientRect(); return [r.width, r.height]; })",
            );
            assert!(!sizes.is_empty(), "{page}");
            assert!(
                sizes.iter().all(|(w, h)| *w > 20.0 && *h > 20.0),
                "{page} at {}: {sizes:?}",
                view.width
            );
            for part in [".live-digits", ".live-unit", ".live-trend"] {
                let out = sticks_out(&s, &format!(".readout.fill {part}"), ".readout");
                assert!(
                    out.iter().all(|px| *px < 0.5),
                    "{part} of {page} at {}: {out:?}",
                    view.width
                );
            }
        }
    }
}

/// The distinct tops and lefts of the strip's values.
fn grid(s: &Session) -> (usize, usize) {
    let edges = |edge: &str| {
        s.eval::<usize>(&format!(
            "new Set([...document.querySelectorAll('.strip .readout')].map(e => \
             Math.round(e.getBoundingClientRect().{edge}))).size"
        ))
    };
    (edges("top"), edges("left"))
}

#[test]
fn the_strip_takes_two_lines_on_a_phone_and_one_on_a_wide_screen() {
    let mut s = Session::new();
    s.open(STRIP, EN);
    assert_eq!(grid(&s), (2, 4));
    let height: f64 =
        s.eval("document.querySelector('.shell-strip').getBoundingClientRect().height");
    assert!(height < 120.0, "{height}");
    // Four digits, a sign and a unit beside a control stay readable, also on the smallest phone,
    // where eight values take a third line instead of getting smaller. (10 px on Windows; a wider
    // font makes the control wider and the numbers a little smaller.)
    let smallest = |s: &Session| -> f64 {
        s.eval(
            "Math.min(...[...document.querySelectorAll('.strip .live-number')]\
             .map(e => parseFloat(getComputedStyle(e).fontSize)))",
        )
    };
    assert!(smallest(&s) >= 9.5, "{}", smallest(&s));
    s.open(STRIP, View::small_phone().lang("en"));
    assert_eq!(grid(&s), (3, 3));
    assert!(smallest(&s) >= 9.5, "{}", smallest(&s));
    s.open(STRIP, View::desktop().lang("en"));
    assert_eq!(grid(&s), (1, 8));
    // The control is a finger wide and high.
    let stop: Vec<f64> = s.eval(
        "(r => [r.width, r.height])(document.querySelector('#strip-stop').getBoundingClientRect())",
    );
    assert!(stop.iter().all(|px| *px >= 44.0), "{stop:?}");
    let region = s.ax_of(".strip");
    assert_eq!(
        (region.role.as_str(), region.name.as_str()),
        ("region", "Plant status")
    );
    // A state without a visible word is still read.
    assert!(s.ax_tree().iter().any(|n| n.name.trim() == "Stale"));
}

#[test]
fn the_strip_stays_in_view_while_the_page_scrolls_and_the_page_changes() {
    let mut s = Session::new();
    for view in [EN, View::desktop().lang("en")] {
        s.open(STRIP, view);
        let top = "document.querySelector('.shell-strip').getBoundingClientRect().top";
        let _: bool = s.eval(
            "(() => { document.querySelector('.strip').dataset.same = 'yes'; \
             window.scrollTo(0, 900); return true; })()",
        );
        s.wait_until("window.scrollY > 500", 3000);
        assert!(s.eval::<f64>(top).abs() < 1.0, "at {}", view.width);
        s.click("#strip-stop");
        assert_eq!(s.text("#stopped"), "1");
        // Back up with the keyboard: a line that gets the focus is not behind the strip.
        s.focus("#line-30");
        for _ in 0..28 {
            s.press("Shift+Tab");
            let hidden: bool = s.eval(
                "document.activeElement.getBoundingClientRect().top < \
                 document.querySelector('.shell-strip').getBoundingClientRect().bottom - 0.5",
            );
            assert!(!hidden, "{:?} at {}", s.focused(), view.width);
        }
        s.click("#to-log");
        s.wait_until("document.querySelector('h1').textContent === 'Log'", 3000);
        assert_eq!(s.attr(".strip", "data-same").as_deref(), Some("yes"));
        s.assert_clean();
    }
}

#[test]
fn a_full_screen_view_scrolls_under_the_strip() {
    let mut s = Session::new();
    for view in [EN, View::desktop().lang("en")] {
        s.open(STRIP_FULL, view);
        let (doc, main): (f64, f64) = s.eval(
            "(() => { const m = document.querySelector('main'); m.scrollTop = 400; \
             const d = document.documentElement; return [d.scrollHeight - d.clientHeight, m.scrollTop]; })()",
        );
        assert!(doc < 1.0, "the document scrolls {doc} at {}", view.width);
        assert!(main > 300.0, "main scrolls: {main}");
        let above: bool = s.eval(
            "document.querySelector('.shell-strip').getBoundingClientRect().bottom <= \
             document.querySelector('main').getBoundingClientRect().top + 0.5",
        );
        assert!(above);
        // main scrolls below the strip, so a sticky bar in it keeps main's own padding and no more.
        let gap: f64 = s.eval(
            "(() => { const m = document.querySelector('main'), b = document.createElement('div'); \
             b.className = 'filter-bar sticky'; b.textContent = 'Bar'; \
             m.querySelector('h1').before(b); m.scrollTop = 500; \
             return b.getBoundingClientRect().top - m.getBoundingClientRect().top \
             - parseFloat(getComputedStyle(m).paddingTop); })()",
        );
        assert!(gap.abs() < 1.0, "{gap} px at {}", view.width);
        s.assert_clean();
    }
}

#[test]
fn ten_values_a_second_move_nothing_in_the_strip() {
    let mut s = Session::new();
    s.open(STRIP, View::small_phone().lang("en"));
    let layouts: usize = {
        let _: bool = s.eval(
            "(() => { const w = window.__w = { seen: new Set(), on: true }; const read = () => { \
             if (!w.on) return; w.seen.add(JSON.stringify([...document.querySelectorAll(\
             '.shell-strip, .strip .readout, .strip .live-number, .strip .live-unit')].map(e => { \
             const r = e.getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map(n => Math.round(n * 10)); }))); \
             requestAnimationFrame(read); }; read(); return true; })()",
        );
        s.sleep_ms(3300);
        s.eval("(() => { window.__w.on = false; return window.__w.seen.size; })()")
    };
    assert_eq!(layouts, 1);
}

#[test]
fn a_maud_page_keeps_its_strip_at_the_top() {
    let mut s = Session::new();
    s.open_page("/maud/live", EN);
    let classes = s.attr(".strip", "class").unwrap_or_default();
    assert_eq!(classes, "strip sticky");
    let inside = sticks_out(&s, ".strip .live-digits", ".readout");
    assert!(inside.iter().all(|px| *px < 0.5), "{inside:?}");
    // What gets the focus stays clear of it, with four values as with eight.
    for view in [
        View::small_phone(),
        View::phone(),
        View::new(699),
        View::desktop(),
    ] {
        s.open_page("/maud/live", view.lang("en"));
        for values in [4, 8] {
            let (strip, room): (f64, f64) = s.eval(&format!(
                "(() => {{ const v = document.querySelector('.strip-values'); \
                 while (v.children.length < {values}) v.append(v.children[0].cloneNode(true)); \
                 return [document.querySelector('.strip').getBoundingClientRect().height, \
                 parseFloat(getComputedStyle(document.documentElement).scrollPaddingTop)]; }})()"
            ));
            assert!(
                strip <= room && room < strip + 110.0,
                "{values} values at {}: {strip} px in {room} px",
                view.width
            );
        }
    }
}

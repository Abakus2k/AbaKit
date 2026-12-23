//! 0.11.0: the timeline step that is a problem, the large bearing pointer, the big notice and the
//! sun and moon icons, in headless Chrome under the production CSP. The Leptos pages are
//! `/data/timeline-problem`, `/data/pointer-sizes`, `/widgets/notice-big` and
//! `/widgets/look-icons` (`pages/v0110_live.rs`), the maud twins stand on `/maud/v0110-live`.

use aba_browser_tests::{Session, View, js_string};

const PAGES: [&str; 4] = [
    "/data/timeline-problem",
    "/data/pointer-sizes",
    "/widgets/notice-big",
    "/widgets/look-icons",
];

fn at(state: &str, rest: &str) -> String {
    format!("[data-state='{state}'] {rest}")
}

/// A number from an element: `e` is it, `r` its box and `c` its computed style.
fn of(s: &Session, selector: &str, expression: &str) -> f64 {
    s.eval(&format!(
        "(() => {{ const e = document.querySelector({}); \
         if (!e) throw new Error('no element ' + {}); \
         const r = e.getBoundingClientRect(), c = getComputedStyle(e); return {expression}; }})()",
        js_string(selector),
        js_string(selector)
    ))
}

fn style(s: &Session, selector: &str, property: &str) -> String {
    s.eval(&format!(
        "getComputedStyle(document.querySelector({})).getPropertyValue({})",
        js_string(selector),
        js_string(property)
    ))
}

/// The paths of the drawing in an element.
fn drawing(s: &Session, selector: &str) -> String {
    s.eval(&format!(
        "[...document.querySelectorAll({} + ' path')].map(p => p.getAttribute('d')).join(' ')",
        js_string(selector)
    ))
}

#[test]
fn the_pages_of_0_11_are_clean() {
    let mut s = Session::new();
    for page in PAGES {
        s.check_page(page);
    }
    for view in View::all() {
        s.open_page("/maud/v0110-live", view);
        s.assert_clean();
        s.assert_no_overflow();
        s.screenshot(&format!("maud-v0110-live-{}", view.slug()));
    }
}

#[test]
fn a_problem_step_has_a_sign_a_word_and_a_shape_of_its_own() {
    let mut s = Session::new();
    let step = at("timeline-problem", ".timeline-step.problem");
    let done = at("timeline-problem", ".timeline-step.done");
    for width in [320, 1280] {
        for (lang, word) in [("en", "Problem"), ("de", "Störung")] {
            s.open("/data/timeline-problem", View::new(width).lang(lang));
            assert_eq!(s.text(&format!("{step} .timeline-state")), word);
            assert_eq!(s.attr(&step, "aria-current"), None);
            // Its own drawing, not the tick.
            let sign = drawing(&s, &format!("{step} .timeline-mark"));
            assert!(!sign.is_empty());
            assert_ne!(sign, drawing(&s, &format!("{done} .timeline-mark")));
            // Told without colour: a square mark among round ones.
            let mark = format!("{step} .timeline-mark");
            assert_eq!(style(&s, &mark, "border-top-left-radius"), "6px");
            assert_eq!(
                style(
                    &s,
                    &format!("{done} .timeline-mark"),
                    "border-top-left-radius"
                ),
                "50%"
            );
            // The line runs on behind it as behind a step that is done.
            let line = |step: &str| -> String {
                s.eval(&format!(
                    "(c => parseFloat(c.borderLeftWidth) > 0 ? c.borderLeftColor : c.borderTopColor)(getComputedStyle(document.querySelector({}), '::before'))",
                    js_string(step)
                ))
            };
            assert_eq!(line(&step), line(&done));
            let side = of(&s, &mark, "r.width");
            assert!((side - 32.0).abs() < 0.5, "{side}");
            s.assert_no_overflow();
            s.screenshot(&format!("timeline-problem-{width}-{lang}"));
        }
        // The danger colour: the mark is filled with it and the word written in it.
        let danger: String = s.eval(
            "(() => { const p = document.createElement('i'); p.style.color = 'var(--danger)'; \
             document.body.append(p); const c = getComputedStyle(p).color; p.remove(); return c; })()",
        );
        assert_eq!(
            style(&s, &format!("{step} .timeline-mark"), "background-color"),
            danger
        );
        assert_eq!(
            style(&s, &format!("{step} .timeline-state"), "color"),
            danger
        );
    }
    // Forced colours take the colours away; the shape and the thick edge stay.
    s.open("/data/timeline-problem", View::phone().lang("en"));
    s.forced_colors(true);
    let mark = format!("{step} .timeline-mark");
    assert_eq!(style(&s, &mark, "border-top-left-radius"), "6px");
    assert_eq!(style(&s, &mark, "border-top-width"), "4px");
    assert_eq!(
        style(&s, &format!("{done} .timeline-mark"), "border-top-width"),
        "2px"
    );
    s.screenshot("timeline-problem-forced");
    s.forced_colors(false);
    s.assert_clean();
}

#[test]
fn a_new_problem_is_said_beside_the_current_step() {
    let mut s = Session::new();
    s.open("/data/timeline-problem", View::phone().lang("en"));
    let current = at("timeline-problem-live", "span[role=status]:nth-of-type(1)");
    let problem = at("timeline-problem-live", "span[role=status]:nth-of-type(2)");
    s.sleep_ms(1300);
    assert_eq!(s.text(&current), "");
    assert_eq!(s.text(&problem), "");
    let says = |s: &Session, region: &str, words: &str| {
        s.wait_until(
            &format!(
                "document.querySelector({}).textContent === {}",
                js_string(region),
                js_string(words)
            ),
            4000,
        );
    };
    s.click("#jam-pump");
    says(&s, &problem, "Pump jammed: Problem, T+0:21");
    assert_eq!(s.text(&current), "", "the step under way did not change");
    // A second one of the same name is said too.
    s.click("#jam-pump");
    says(&s, &problem, "Pump jammed: Problem, T+0:34");
    // The last step done is said, and no problem once more.
    s.click("#cut-off");
    says(&s, &current, "Cut-off: Done");
    assert_eq!(s.text(&problem), "Pump jammed: Problem, T+0:34");
    s.assert_clean();
}

#[test]
fn a_large_pointer_is_larger_and_its_words_fit() {
    let mut s = Session::new();
    for width in [320, 1280] {
        s.open("/data/pointer-sizes", View::new(width).lang("en"));
        let part = |state: &str, class: &str| at(state, class);
        let font = |s: &Session, state: &str| {
            of(s, &part(state, ".pointer-main"), "parseFloat(c.fontSize)")
        };
        let dial = |s: &Session, state: &str| of(s, &part(state, ".pointer-dial"), "r.width");
        assert!(
            font(&s, "pointer-big") > font(&s, "pointer-default") * 1.2,
            "{width}: {} {}",
            font(&s, "pointer-big"),
            font(&s, "pointer-default")
        );
        assert!(dial(&s, "pointer-big") > dial(&s, "pointer-default") + 20.0);
        if width == 1280 {
            assert!(
                font(&s, "pointer-big") >= 70.0,
                "{}",
                font(&s, "pointer-big")
            );
            assert!(
                dial(&s, "pointer-big") >= 250.0,
                "{}",
                dial(&s, "pointer-big")
            );
        } else {
            assert!(
                font(&s, "pointer-big") >= 36.0,
                "{}",
                font(&s, "pointer-big")
            );
        }
        fits(&s, width);
        s.assert_no_overflow();
        s.screenshot(&format!("pointer-sizes-{width}"));
        // A long distance makes the words as small as their place needs, and no smaller.
        s.click("#farther");
        s.wait_until(
            &format!(
                "document.querySelector({}).textContent.includes('km')",
                js_string(&at("pointer-big", ".pointer-far"))
            ),
            2000,
        );
        fits(&s, width);
        s.assert_no_overflow();
        s.assert_clean();
    }
}

/// The same in the widest system fonts there are (a Linux desktop's DejaVu Sans; Verdana where that
/// is not installed): the words of a long distance are made small enough for them too.
#[test]
fn a_large_pointers_words_fit_in_a_wide_font() {
    let mut s = Session::new();
    for width in [320, 390, 1280] {
        s.open("/data/pointer-sizes", View::new(width).lang("en"));
        let _: bool = s.eval(
            "(() => { const css = new CSSStyleSheet(); \
             css.replaceSync('* { font-family: \"DejaVu Sans\", Verdana, sans-serif !important; }'); \
             document.adoptedStyleSheets = [...document.adoptedStyleSheets, css]; return true; })()",
        );
        fits(&s, width);
        s.assert_clean();
    }
}

/// A box too small for all of it: what does not fit runs out at its end, nothing past its top.
#[test]
fn a_filling_pointer_in_a_box_too_small_never_runs_past_its_top() {
    let mut s = Session::new();
    s.open("/data/pointer-sizes", View::new(320).lang("en"));
    let over: Vec<f64> = s.eval(
        "(() => { const p = document.querySelector(\"[data-state='pointer-fill-small'] .pointer\"); \
         const box = p.getBoundingClientRect(); const all = [...p.querySelectorAll('.pointer-dial, .pointer-words')]; \
         return [Math.min(...all.map(e => e.getBoundingClientRect().top)) - box.top, \
         Math.max(...all.map(e => e.getBoundingClientRect().bottom)) - box.bottom]; })()",
    );
    assert!(over[1] > 1.0, "the box is meant to be too small: {over:?}");
    assert!(over[0] >= -1.0, "past the top: {over:?}");
    s.assert_clean();
}

/// No piece of a large pointer's words runs out of its words' column or out of its box.
fn fits(s: &Session, width: u32) {
    let out: Vec<String> = s.eval(
        "(() => { const out = []; \
         for (const p of document.querySelectorAll('.pointer.big, .pointer.fill')) { \
           const box = p.getBoundingClientRect(), words = p.querySelector('.pointer-words').getBoundingClientRect(); \
           const state = p.closest('[data-state]').dataset.state; \
           /* too small on purpose: its own test */ if (state === 'pointer-fill-small') continue; \
           for (const e of p.querySelectorAll('.pointer-way, .pointer-far, .pointer-state, .pointer-dial, .pointer-label, .pointer-from, .pointer-turn')) { \
             const r = e.getBoundingClientRect(); \
             const inner = e.matches('.pointer-way, .pointer-far, .pointer-state'); \
             const limit = inner ? words : box; \
             if (r.left < limit.left - 1 || r.right > limit.right + 1 || r.bottom > box.bottom + 1 || r.top < box.top - 1) \
               out.push(state + ' ' + e.className + ' ' + [r.left, r.right, r.top, r.bottom].map(Math.round) + ' in ' + [limit.left, limit.right, box.top, box.bottom].map(Math.round)); \
             if (e.scrollWidth > e.clientWidth + 1 && e.clientWidth > 0) out.push(state + ' ' + e.className + ' overflows'); \
           } \
         } return out; })()",
    );
    assert!(out.is_empty(), "at {width}: {out:?}");
}

#[test]
fn a_filling_pointer_takes_its_box() {
    let mut s = Session::new();
    for width in [320, 1280] {
        s.open("/data/pointer-sizes", View::new(width).lang("en"));
        let pointer = |state: &str| at(state, ".pointer");
        let part = |state: &str, class: &str| at(state, class);
        for state in ["pointer-fill-wide", "pointer-fill-tall"] {
            let (box_height, around) = (
                of(&s, &pointer(state), "r.height"),
                of(
                    &s,
                    &pointer(state),
                    "e.parentElement.getBoundingClientRect().height",
                ),
            );
            assert!(
                (box_height - around).abs() < 1.0,
                "{state} {width}: {box_height} in {around}"
            );
        }
        // Words under the dial in a box higher than wide, beside it in a wide one.
        let tall_dial = of(&s, &part("pointer-fill-tall", ".pointer-dial"), "r.bottom");
        let tall_words = of(&s, &part("pointer-fill-tall", ".pointer-words"), "r.top");
        assert!(
            tall_words >= tall_dial - 1.0,
            "{width}: {tall_words} {tall_dial}"
        );
        let wide_dial = of(&s, &part("pointer-fill-wide", ".pointer-dial"), "r.right");
        let wide_words = of(&s, &part("pointer-fill-wide", ".pointer-words"), "r.left");
        if width == 1280 {
            assert!(wide_words >= wide_dial - 1.0, "{wide_words} {wide_dial}");
            // The box of 300 px: the dial takes most of its height.
            let dial = of(&s, &part("pointer-fill-wide", ".pointer-dial"), "r.height");
            assert!(dial >= 230.0, "{dial}");
            let font = of(
                &s,
                &part("pointer-fill-wide", ".pointer-main"),
                "parseFloat(c.fontSize)",
            );
            assert!(font >= 60.0, "{font}");
        }
        // Without a height of its own it is 16 rem high and its sizes follow the width.
        let auto = of(&s, &pointer("pointer-fill-auto"), "r.height");
        assert!(auto >= 255.0, "{width}: {auto}");
        let dial = of(&s, &part("pointer-fill-auto", ".pointer-dial"), "r.width");
        if width == 1280 {
            assert!(dial >= 155.0, "{dial}");
        } else {
            assert!(dial >= 96.0, "{dial}");
        }
        fits(&s, width);
        s.screenshot(&format!("pointer-fill-{width}"));
        s.assert_clean();
    }
}

#[test]
fn a_big_notice_is_larger_and_larger_still_in_the_legible_look() {
    let mut s = Session::new();
    for width in [320, 1280] {
        s.open("/widgets/notice-big", View::new(width).lang("en"));
        let font = |state: &str| {
            of(
                &s,
                &at(state, ".notice.error .notice-body"),
                "parseFloat(c.fontSize)",
            )
        };
        let icon = |state: &str| of(&s, &at(state, ".notice.error > .icon"), "r.width");
        let (normal, big, legible) = (
            font("notice-normal-kinds"),
            font("notice-big-kinds"),
            font("notice-big-legible"),
        );
        assert!(big >= normal * 1.4, "{width}: {big} {normal}");
        assert!(legible > big, "{width}: {legible} {big}");
        assert!(
            icon("notice-big-kinds") >= 2.0 * icon("notice-normal-kinds"),
            "{width}"
        );
        assert!(
            icon("notice-big-legible") > icon("notice-big-kinds"),
            "{width}"
        );
        // The same kinds: their colours are the normal ones'.
        for kind in ["info", "ok", "warn", "error"] {
            let of_kind = |state: &str| {
                style(
                    &s,
                    &at(state, &format!(".notice.{kind}")),
                    "background-color",
                )
            };
            assert_eq!(
                of_kind("notice-big-kinds"),
                of_kind("notice-normal-kinds"),
                "{kind}"
            );
        }
        s.assert_no_overflow();
        s.screenshot(&format!("notice-big-{width}"));
        s.assert_clean();
    }
}

#[test]
fn the_sun_the_bright_sun_and_the_moon_are_drawn() {
    let mut s = Session::new();
    s.open("/widgets/look-icons", View::phone().lang("en"));
    let button = |n: usize| at("look-switch", &format!(".icon-btn:nth-child({n})"));
    let mut drawings = std::collections::HashSet::new();
    for n in 1..=3 {
        let icon = format!("{} .icon", button(n));
        assert!(of(&s, &icon, "r.width") >= 20.0);
        // The strokes reach across the 24 px grid: something is drawn, and inside it.
        let reach = of(
            &s,
            &icon,
            "(() => { const b = e.getBBox(); return b.x >= 0 && b.y >= 0 && b.x + b.width <= 24 && b.y + b.height <= 24 ? b.width : -1; })()",
        );
        assert!(reach >= 17.0, "{n}: {reach}");
        assert!(drawings.insert(drawing(&s, &icon)), "two alike");
    }
    s.screenshot("look-icons");
    s.open("/existing/icons", View::desktop().lang("en"));
    let names: Vec<String> =
        s.eval("[...document.querySelectorAll(\"[data-state='all'] dt\")].map(d => d.textContent)");
    for name in ["Sun", "SunBright", "Moon"] {
        assert!(
            names.iter().any(|n| n == name),
            "{name} not on the icons page"
        );
    }
    s.assert_clean();
}

/// The two twins draw the same: the height of every step, of the big pointer and the parts of the
/// filling one and of the big notice, each in a place of one width on both pages.
#[test]
fn the_twins_draw_the_same() {
    let mut s = Session::new();
    let heights = |s: &Session, state: &str, place: &str, block: &str| -> Vec<f64> {
        s.eval(&format!(
            "(() => {{ document.querySelector({}).style.width = '700px'; \
             return [...document.querySelectorAll({})].map(e => Math.round(e.getBoundingClientRect().height)); }})()",
            js_string(&at(state, place)),
            js_string(&at(state, block))
        ))
    };
    let blocks = [
        (
            "/data/timeline-problem",
            "timeline-problem",
            ".timeline",
            ".timeline-step",
        ),
        (
            "/data/pointer-sizes",
            "pointer-big",
            ".pointer",
            ".pointer > *",
        ),
        (
            "/data/pointer-sizes",
            "pointer-fill-wide",
            ".pointer",
            ".pointer > *",
        ),
        (
            "/widgets/notice-big",
            "notice-big-kinds",
            ".notice.error",
            ".notice.error > *",
        ),
    ];
    for (page, state, place, block) in blocks {
        s.open(page, View::desktop().lang("en"));
        let leptos = heights(&s, state, place, block);
        s.open_page("/maud/v0110-live", View::desktop().lang("en"));
        let maud = heights(&s, state, place, block);
        assert!(!leptos.is_empty(), "{state}");
        assert_eq!(leptos, maud, "{state} {block}");
    }
}

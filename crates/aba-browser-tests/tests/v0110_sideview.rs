//! 0.11.0: `SideView` in headless Chrome under the production CSP: one scale in both directions
//! measured on what is drawn, lying and standing, labels that cover nothing, the legible look and
//! a 320 px phone. The Leptos page is `pages/v0110_sideview.rs` of the gallery, the maud twin
//! stands on `/maud/side-view`.

use aba_browser_tests::{Session, View, js_string};

const PAGE: &str = "/data/side-view";
const MAUD: &str = "/maud/side-view";
const PALETTES: [&str; 5] = ["aba", "ember", "ocean", "plum", "contrast"];
const EN: View = View::desktop().lang("en");

fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

/// The width and height on screen of what `selector` finds first.
fn size(s: &Session, selector: &str) -> (f64, f64) {
    s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); return [r.width, r.height]; }})()",
        js_string(selector)
    ))
}

/// Which of the two drawings of a figure can be seen: `lying`, `standing` or both.
fn shown(s: &Session, state: &str) -> Vec<String> {
    s.eval(&format!(
        "[...document.querySelectorAll({})].filter(e => e.getClientRects().length).map(e => e.classList.contains('lying') ? 'lying' : 'standing')",
        js_string(&at(state, ".sideview-draw"))
    ))
}

/// What is wrong with the labels of the visible drawings in `state`: two that overlap, a leader
/// line that runs through one, or one that leaves its figure.
fn covered(s: &Session, state: &str) -> Vec<String> {
    s.eval(&format!(
        "(() => {{ const bad = []; \
         for (const figure of document.querySelectorAll({})) {{ \
           const box = figure.getBoundingClientRect(); \
           const seen = q => [...figure.querySelectorAll(q)].filter(e => e.getClientRects().length); \
           const texts = seen('text').map(e => [e.textContent, e.getBoundingClientRect()]); \
           const lines = seen('line.sideview-leader').map(e => e.getBoundingClientRect()); \
           texts.forEach(([name, a], i) => {{ \
             if (a.left < box.left - 1 || a.right > box.right + 1) bad.push(name + ' leaves the figure ' + (a.right - box.right)); \
             texts.slice(i + 1).forEach(([other, b]) => {{ \
               if (a.left < b.right - 1 && b.left < a.right - 1 && a.top < b.bottom - 3 && b.top < a.bottom - 3) bad.push(name + ' on ' + other); \
             }}); \
             lines.forEach(l => {{ \
               if (l.left < a.right - 2 && l.right > a.left + 2 && l.top < a.bottom - 4 && l.bottom > a.top + 4) bad.push('a line through ' + name); \
             }}); \
           }}); \
         }} \
         return bad; }})()",
        js_string(&at(state, "figure"))
    ))
}

#[test]
fn the_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page(PAGE);
    for view in View::all() {
        s.open_page(MAUD, view);
        s.assert_no_overflow();
        s.assert_clean();
    }
}

#[test]
fn the_page_is_clean_in_every_palette() {
    let mut s = Session::new();
    for palette in PALETTES {
        for view in [
            View::small_phone().palette(palette).light(),
            View::desktop().palette(palette).dark(),
        ] {
            s.open(PAGE, view);
            s.assert_no_overflow();
            s.screenshot(&format!("side-view-{}", view.slug()));
            s.assert_clean();
        }
    }
}

/// The plate of 2 m by 20 cm: its drawn box on screen.
fn plate(s: &Session, state: &str, way: &str) -> (f64, f64) {
    size(
        s,
        &at(state, &format!(".sideview-draw.{way} .sideview-line")),
    )
}

#[test]
fn a_metre_is_as_long_along_and_across_and_the_drawing_fills_its_box() {
    let mut s = Session::new();
    for view in [View::small_phone().lang("en"), View::phone().lang("en"), EN] {
        s.open(PAGE, view);
        let (w, h) = plate(&s, "side-lying", "lying");
        assert!((w / h - 10.0).abs() < 0.1, "lying {w} x {h}");
        // As wide as the figure, without the 10 px at each side.
        let (figure, _) = size(&s, &at("side-lying", "figure"));
        assert!((w - (figure - 20.0)).abs() < 1.5, "{w} in {figure}");

        let (w, h) = plate(&s, "side-standing", "standing");
        assert!((h / w - 10.0).abs() < 0.1, "standing {w} x {h}");
        // As high as its box of 640 px, less the title and the room above and below; a narrow
        // box holds it to twice its width, so the labels keep their half.
        let (wide, draw) = size(&s, &at("side-standing", ".sideview-draw"));
        assert!(draw > 590.0, "{draw}");
        let want = (draw - 16.0).min(2.0 * wide);
        assert!((h - want).abs() < 1.5, "{h} in {wide} x {draw}");
        // It draws inside the box the app gave it.
        let inside: bool = s.eval(&format!(
            "(() => {{ const b = document.querySelector({}).getBoundingClientRect(); \
             const f = document.querySelector({}).getBoundingClientRect(); \
             return f.bottom <= b.bottom + 1; }})()",
            js_string(&at("side-standing", "[data-box]")),
            js_string(&at("side-standing", "figure")),
        ));
        assert!(inside);
        s.assert_clean();
    }
}

#[test]
fn a_drawing_without_a_direction_stands_where_its_box_is_narrow() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    assert_eq!(shown(&s, "side-follows"), ["lying"]);
    assert_eq!(shown(&s, "side-narrow"), ["standing"]);
    assert_eq!(shown(&s, "side-lying"), ["lying"]);
    assert_eq!(shown(&s, "side-standing"), ["standing"]);
    let (_, h) = size(&s, &at("side-narrow", ".sideview-draw.standing"));
    assert!((h - 480.0).abs() < 1.0, "480 px without a height: {h}");
    s.open(PAGE, View::small_phone().lang("en"));
    assert_eq!(shown(&s, "side-follows"), ["standing"]);
    assert_eq!(shown(&s, "side-lying"), ["lying"]);
    s.assert_no_overflow();
    s.screenshot("side-view-320");
    s.open_page(MAUD, View::small_phone().lang("en"));
    assert_eq!(shown(&s, "side-follows"), ["standing"]);
    s.assert_no_overflow();
    s.open_page(MAUD, EN);
    assert_eq!(shown(&s, "side-follows"), ["lying"]);
}

#[test]
fn labels_cover_nothing_at_any_width() {
    let mut s = Session::new();
    for (page, states) in [
        (
            PAGE,
            &[
                "side-follows",
                "side-lying",
                "side-standing",
                "side-narrow",
                "side-boxed",
                "side-tiny",
                "side-legible",
                "side-odd",
            ][..],
        ),
        (MAUD, &["side-follows", "side-lying", "side-standing"][..]),
    ] {
        for width in [320, 390, 540, 900, 1280] {
            let view = View::new(width).lang("en");
            if page == MAUD {
                s.open_page(page, view);
            } else {
                s.open(page, view);
            }
            for state in states {
                assert_eq!(
                    covered(&s, state),
                    Vec::<String>::new(),
                    "{page} {state} at {width}"
                );
            }
            // German labels are longer.
            if page == PAGE {
                s.open(page, view.lang("de"));
                for state in states {
                    assert_eq!(
                        covered(&s, state),
                        Vec::<String>::new(),
                        "{state} de {width}"
                    );
                }
            }
        }
    }
    s.open(PAGE, EN);
    s.screenshot("side-view-labels");
}

/// Each leader line starts at its mark: the middle of every mark has a line of the drawing
/// through it.
fn marks_without_a_line(s: &Session, state: &str, way: &str) -> u32 {
    s.eval(&format!(
        "(() => {{ const draw = document.querySelector({}); \
         const lines = [...draw.querySelectorAll('.sideview-over line')].map(e => e.getBoundingClientRect()); \
         return [...draw.querySelectorAll('.sideview-ring')].filter(m => {{ \
           const r = m.getBoundingClientRect(); const x = r.left + r.width / 2, y = r.top + r.height / 2; \
           return !lines.some(l => {}); \
         }}).length; }})()",
        js_string(&at(state, &format!(".sideview-draw.{way}"))),
        if way == "lying" {
            "Math.abs(l.left - x) < 1.5"
        } else {
            "Math.abs(l.top - y) < 1.5"
        }
    ))
}

#[test]
fn a_mark_and_its_label_stand_at_the_same_place() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    assert_eq!(marks_without_a_line(&s, "side-lying", "lying"), 0);
    assert_eq!(marks_without_a_line(&s, "side-standing", "standing"), 0);
    // The mark at 0 m stands at the plate's front edge, the one at 2 m at its end.
    let ends: Vec<f64> = s.eval(&format!(
        "(() => {{ const d = document.querySelector({}); const p = d.querySelector('.sideview-line').getBoundingClientRect(); \
         const m = [...d.querySelectorAll('.sideview-ring')].map(e => e.getBoundingClientRect()).map(r => r.left + r.width / 2); \
         return [m[0] - p.left, m[m.length - 1] - p.right]; }})()",
        js_string(&at("side-lying", ".sideview-draw.lying"))
    ));
    assert!(ends.iter().all(|d| d.abs() < 1.5), "{ends:?}");
}

#[test]
fn a_drawing_that_follows_a_low_narrow_box_stays_inside_it() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    assert_eq!(shown(&s, "side-boxed"), ["standing"]);
    let (_, figure) = size(&s, &at("side-boxed", "figure"));
    assert!((figure - 300.0).abs() < 1.5, "{figure} in 300");
    s.assert_clean();
}

#[test]
fn the_legible_look_in_high_contrast_takes_the_system_s_colours() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    s.forced_colors(true);
    // A colour of the theme's that must not show: forced colours have the system's.
    let odd: bool = s.eval(&format!(
        "(() => {{ const f = document.querySelector({}); f.style.setProperty('--text', 'rgb(1, 2, 3)'); \
         const t = getComputedStyle(f.querySelector('.sideview-draw.lying text')).fill; \
         const l = getComputedStyle(f.querySelector('.sideview-leader')).stroke; \
         return t === 'rgb(1, 2, 3)' || l === 'rgb(1, 2, 3)'; }})()",
        js_string(&at("side-legible", "figure"))
    ));
    assert!(!odd, "a theme colour under forced colours");
    s.forced_colors(false);
    s.assert_clean();
}

#[test]
fn the_legible_look_draws_thicker_lines() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    let width = |state: &str, what: &str, property: &str| -> f64 {
        s.eval(&format!(
            "parseFloat(getComputedStyle(document.querySelector({})).getPropertyValue({}))",
            js_string(&at(state, what)),
            js_string(property)
        ))
    };
    for line in [
        ".sideview-line.outside",
        ".sideview-line.inside",
        ".sideview-line.highlighted",
        ".sideview-ring",
    ] {
        let plain = width("side-follows", line, "stroke-width");
        let legible = width("side-legible", line, "stroke-width");
        assert!(legible > plain, "{line}: {plain} {legible}");
    }
    assert!(
        width("side-legible", "text", "font-size") > width("side-follows", "text", "font-size")
    );
    // The kinds differ without colour: in width, and the inner one in its dashes.
    let w = |kind: &str| {
        width(
            "side-follows",
            &format!(".sideview-line.{kind}"),
            "stroke-width",
        )
    };
    assert!(w("highlighted") > w("outside") && w("outside") > w("inside"));
    let dashed: String = s.eval(&format!(
        "getComputedStyle(document.querySelector({})).strokeDasharray",
        js_string(&at("side-follows", ".sideview-line.inside"))
    ));
    assert_ne!(dashed, "none");
}

#[test]
fn a_moved_mark_is_drawn_and_told_anew() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    let said = at("side-follows", ".sr-only");
    assert!(
        s.text(&said)
            .contains("Centre of mass to Centre of buoyancy: 5 cm."),
        "{}",
        s.text(&said)
    );
    let mark = at(
        "side-follows",
        ".sideview-draw.lying .sideview-mark:last-of-type",
    );
    let before = s.attr(&mark, "x");
    s.click(&at("side-follows", "button"));
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.includes('buoyancy: 40 cm.')",
            js_string(&said)
        ),
        3000,
    );
    assert_ne!(s.attr(&mark, "x"), before);
    assert_eq!(covered(&s, "side-follows"), Vec::<String>::new());
    s.assert_clean();
}

#[test]
fn a_screen_reader_reads_a_named_figure_and_not_the_drawing() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    s.assert_ax("figure", "Plate, lying");
    let read: Vec<String> = s.ax_tree().into_iter().map(|node| node.name).collect();
    assert!(
        read.iter()
            .any(|n| n.contains("Lifting eye to Centre of mass: 5 cm.")),
        "the sentence is read"
    );
    assert!(
        !read.iter().any(|n| n == "2.0 m"),
        "the ruler's numbers are not"
    );
    let odd = at("side-odd", "figure:last-of-type .sideview-empty");
    assert_eq!(s.text(&odd), "No drawing");
}

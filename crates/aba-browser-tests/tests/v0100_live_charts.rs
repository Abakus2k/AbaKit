//! 0.10.0: the live chart, the ground track and the bearing pointer, in headless Chrome under the
//! production CSP. The Leptos pages are in `pages/live_charts.rs` of the gallery, the maud twins
//! stand on `/maud/live-charts`.

use aba_browser_tests::{Session, View, js_string};

const EN: View = View::phone().lang("en");
const PALETTES: [&str; 5] = ["aba", "ember", "ocean", "plum", "contrast"];
const PAGES: [&str; 3] = ["/data/live-chart", "/data/ground-track", "/data/bearing"];

fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

// ---- the pages are clean ----------------------------------------------------------------------

#[test]
fn the_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    for page in PAGES {
        s.check_page(page);
    }
    for view in View::all() {
        s.open_page("/maud/live-charts", view);
        s.assert_clean();
        s.assert_no_overflow();
        s.screenshot(&format!("maud-live-charts-{}", view.slug()));
    }
}

#[test]
fn the_pages_are_clean_in_every_palette() {
    for page in PAGES {
        let mut s = Session::new();
        for palette in PALETTES {
            let view = View::small_phone().palette(palette);
            for view in [view.light(), view.dark()] {
                s.open(page, view);
                s.assert_no_overflow();
                s.screenshot(&format!("{}-{}", page.replace('/', "-"), view.slug()));
                s.assert_clean();
            }
        }
    }
}

/// Every element `selector` finds is a finger wide and high.
fn assert_target(s: &Session, selector: &str) {
    let sizes: Vec<(f64, f64)> = s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => {{ const r = e.getBoundingClientRect(); return [r.width, r.height]; }})",
        js_string(selector)
    ));
    assert!(!sizes.is_empty(), "{selector}");
    let small = sizes.iter().any(|(w, h)| *w < 44.0 || *h < 44.0);
    assert!(!small, "{selector}: {sizes:?}");
}

/// For the elements `inner` finds: how far the worst one sticks out of its closest `outer`, in px.
fn sticks_out(s: &Session, inner: &str, outer: &str) -> f64 {
    s.eval(&format!(
        "Math.max(0, ...[...document.querySelectorAll({})].map(e => {{ const r = e.getBoundingClientRect(); \
         const o = e.closest({}).getBoundingClientRect(); \
         return Math.max(o.left - r.left, r.right - o.right, o.top - r.top, r.bottom - o.bottom); }}))",
        js_string(inner),
        js_string(outer)
    ))
}

// ---- live chart -------------------------------------------------------------------------------

#[test]
fn a_live_chart_keeps_its_texts_inside_at_every_width() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::phone(), View::desktop()] {
        s.open("/data/live-chart", view.lang("en"));
        let out = sticks_out(&s, ".chart-now text", ".chart");
        assert!(out < 0.5, "{out} at {}", view.width);
        // Room for the lines themselves.
        let plot: f64 =
            s.eval("document.querySelector('.chart-plot').getBoundingClientRect().width");
        assert!(plot > 150.0, "{plot}");
        assert_target(&s, &at("live-chart", ".icon-btn"));
    }
}

#[test]
fn a_live_chart_grows_a_few_times_a_second_and_moves_nothing() {
    let mut s = Session::new();
    s.open("/data/live-chart", EN);
    let _: bool = s.eval(&format!(
        "(() => {{ const root = document.querySelector({}); const w = window.__w = {{ drawn: 0, said: 0, boxes: new Set(), on: true }}; \
         const path = root.querySelector('.chart-path'); \
         new MutationObserver(() => w.drawn++).observe(path, {{ attributes: true }}); \
         new MutationObserver(() => w.said++).observe(root.querySelector('.sr-only'), {{ childList: true, characterData: true, subtree: true }}); \
         const read = () => {{ if (!w.on) return; w.boxes.add(JSON.stringify([...root.querySelectorAll('figure, .chart-plot, #under-chart, .icon-btn')] \
           .map(e => {{ const r = e.getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map(Math.round); }}))); requestAnimationFrame(read); }}; \
         read(); return true; }})()",
        js_string(&at("live-chart", ""))
    ));
    s.sleep_ms(4000);
    let (drawn, said, boxes): (u32, u32, usize) = s.eval(
        "(() => { const w = window.__w; w.on = false; return [w.drawn, w.said, w.boxes.size]; })()",
    );
    assert!((8..=22).contains(&drawn), "{drawn} drawings in 4 s");
    assert!((1..=3).contains(&said), "{said} new summaries in 4 s");
    assert_eq!(boxes, 1, "something moved");
    // No live region: it is read when a person goes there.
    let regions: usize = s.eval(
        "document.querySelectorAll('.chart-now [aria-live], .chart-now [role=status]').length",
    );
    assert_eq!(regions, 0);
}

#[test]
fn a_live_chart_stops_and_goes_on_by_its_button_and_keeps_every_point() {
    let mut s = Session::new();
    s.open("/data/live-chart", EN);
    let path = "document.querySelector('.chart-now .chart-path').getAttribute('d')";
    let button = at("live-chart", ".icon-btn");
    assert_eq!(s.attr(&button, "aria-label").as_deref(), Some("Pause"));
    s.focus(&button);
    s.press("Enter");
    s.wait_for(&at("live-chart", ".chart-paused"), 3000);
    let (one, count): (String, u32) = (
        s.eval(path),
        s.eval("Number(document.querySelector('[data-points]').dataset.points)"),
    );
    s.sleep_ms(900);
    assert_eq!(s.eval::<String>(path), one, "it stands still");
    let later: u32 = s.eval("Number(document.querySelector('[data-points]').dataset.points)");
    assert!(later > count + 5, "the points go on");
    assert_eq!(s.attr(&button, "aria-label").as_deref(), Some("Continue"));
    s.press("Enter");
    s.wait_until(&format!("{path} !== {}", js_string(&one)), 3000);
    assert!(!s.exists(&at("live-chart", ".chart-paused")));
    s.assert_clean();
}

#[test]
fn a_live_chart_is_a_picture_with_words() {
    let mut s = Session::new();
    s.open("/data/live-chart", EN);
    let node = s.ax_of(&at("live-chart-gaps", ".chart-lines"));
    assert_eq!(
        node.name.split(" Tank: ").next().unwrap_or(""),
        "Three series with a hole and marks close to each other"
    );
    for part in [
        "Tank: last 0 kPa",
        "Time 0:00 to 1:30.",
        "Armed at 0:10.",
        "Empty: 0 kPa.",
    ] {
        assert!(node.name.contains(part), "{part} in {}", node.name);
    }
    // The hole is in the picture: two pieces.
    let d = s
        .attr(&at("live-chart-gaps", ".chart-path"), "d")
        .unwrap_or_default();
    assert_eq!(d.matches('M').count(), 2);
    assert!(
        s.text(&at("live-chart-empty", ".chart-empty"))
            .contains("No values yet")
    );
}

/// What drawing costs after a quarter of an hour of ten points a second, in three series. The
/// processor is slowed down by six, about a phone of the middle class; `ABA_SOAK_SECS` runs it
/// longer than the ten seconds of the suite.
#[test]
fn a_live_chart_stays_smooth_after_a_quarter_of_an_hour() {
    let secs: u64 = std::env::var("ABA_SOAK_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(10);
    let mut s = Session::new();
    s.open("/data/live-chart-long", EN);
    s.slow_down(6.0);
    s.sleep_ms(1500);
    let _: bool = s.eval(
        "(() => { const w = window.__w = { frames: [], long: [], drawn: 0, on: true, last: performance.now() }; \
         new PerformanceObserver(l => l.getEntries().forEach(e => w.long.push(e.duration))).observe({ type: 'longtask' }); \
         new MutationObserver(() => w.drawn++).observe(document.querySelector('.chart-path'), { attributes: true }); \
         const read = () => { const now = performance.now(); w.frames.push(now - w.last); w.last = now; if (w.on) requestAnimationFrame(read); }; \
         requestAnimationFrame(read); return true; })()",
    );
    s.sleep_ms(secs * 1000);
    let m: Vec<f64> = s.eval(
        "(() => { const w = window.__w; w.on = false; const f = w.frames.slice(1).sort((a, b) => a - b); \
         const at = q => f[Math.floor((f.length - 1) * q)] || 0; \
         return [f.length, at(0.5), at(0.95), at(0.99), f[f.length - 1], w.long.length, Math.max(0, ...w.long), w.drawn, \
           Number(document.querySelector('[data-points]').dataset.points), \
           Math.max(...[...document.querySelectorAll('.chart-path')].map(p => p.getAttribute('d').length)), \
           document.querySelectorAll('.chart-now *').length]; })()",
    );
    eprintln!(
        "live chart, processor / 6, {secs} s: {} frames, median {:.1} ms, 95 % {:.1} ms, 99 % {:.1} ms, longest {:.1} ms; \
         {} long tasks (longest {:.0} ms); {} drawings; {} points a series; {} characters a path; {} elements",
        m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8], m[9], m[10]
    );
    assert!(m[7] >= secs as f64 * 2.0, "{} drawings", m[7]);
    assert!(m[9] < 40_000.0, "a path of {} characters", m[9]);
    assert!(m[10] < 120.0, "{} elements", m[10]);
    // Generous: the suite shares its processor. The numbers of a quiet run are in docs/charts.md.
    assert!(
        m[1] < 60.0 && m[6] < 400.0,
        "median {}, longest task {}",
        m[1],
        m[6]
    );
}

// ---- ground track -----------------------------------------------------------------------------

#[test]
fn a_ground_track_is_square_and_keeps_its_texts_inside_and_at_their_size() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::phone(), View::desktop()] {
        s.open("/data/ground-track", view.lang("en"));
        let boxes: Vec<(f64, f64)> = s.eval(
            "[...document.querySelectorAll('.track-plot')].map(e => { const r = e.getBoundingClientRect(); return [r.width, r.height]; })",
        );
        assert_eq!(boxes.len(), 5);
        assert!(boxes.iter().all(|(w, h)| (w - h).abs() < 1.0), "{boxes:?}");
        let out = sticks_out(&s, ".track-plot text", ".track-plot");
        assert!(out < 1.0, "{out} at {}", view.width);
        let scale: f64 = s.eval(
            "(svg => svg.getBoundingClientRect().width / svg.viewBox.baseVal.width)(document.querySelector('.track-plot > svg'))",
        );
        assert!((scale - 1.0).abs() < 0.02, "drawn at its own size: {scale}");
        assert_target(&s, &at("ground-track", ".track-zoom .icon-btn"));
    }
}

#[test]
fn a_ground_track_zooms_by_its_buttons_and_they_keep_the_focus_at_the_end() {
    let mut s = Session::new();
    s.open("/data/ground-track", EN);
    let scale = || at("ground-track", ".track-plot text:last-of-type");
    assert_eq!(s.text(&scale()), "500 m");
    s.focus(&at("ground-track", ".icon-btn[aria-label='Zoom in']"));
    s.press("Enter");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent === '200 m'",
            js_string(&scale())
        ),
        3000,
    );
    for _ in 0..8 {
        s.press("Enter");
    }
    let button = at("ground-track", ".icon-btn[aria-label='Zoom in']");
    assert_eq!(s.attr(&button, "aria-disabled").as_deref(), Some("true"));
    let still: bool = s.eval(&format!(
        "document.activeElement === document.querySelector({})",
        js_string(&button)
    ));
    assert!(still, "{:?}", s.focused());
    // Zoomed in it shows the newest point.
    let inside: bool = s.eval(&format!(
        "(() => {{ const h = document.querySelector({}).getBoundingClientRect(); const p = document.querySelector('.track-plot').getBoundingClientRect(); \
         return h.left > p.left && h.right < p.right && h.top > p.top && h.bottom < p.bottom; }})()",
        js_string(&at("ground-track", ".track-head"))
    ));
    assert!(inside);
    s.screenshot("ground-track-zoomed");
    s.assert_clean();
}

#[test]
fn a_ground_track_says_where_things_are() {
    let mut s = Session::new();
    s.open("/data/ground-track", EN);
    let node = s.ax_of(&at("ground-track", ".track-plot > svg"));
    for part in [
        "Newest position: ",
        " of Base.",
        "Landing point: 494 m northeast of Base.",
        "Circle of doubt: 90 m",
    ] {
        assert!(node.name.contains(part), "{part} in {}", node.name);
    }
    assert!(
        s.text(&at("ground-track-none", ".track-none"))
            .contains("No position yet")
    );
    // It grows once a second and stays where it is.
    let path = at("ground-track-live", ".track-path");
    let before = s.attr(&path, "d");
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('d') !== {}",
            js_string(&path),
            js_string(&before.unwrap_or_default())
        ),
        4000,
    );
}

// ---- bearing pointer --------------------------------------------------------------------------

/// The angle the arrow is drawn at now, 0 to 360.
fn arrow(s: &Session) -> f64 {
    s.eval(&format!(
        "(() => {{ const m = document.querySelector({}).getScreenCTM(); return (Math.atan2(m.b, m.a) * 180 / Math.PI + 360) % 360; }})()",
        js_string(&at("bearing-live", ".pointer-arrow"))
    ))
}

#[test]
fn a_pointer_turns_the_short_way_and_smoothly() {
    let mut s = Session::new();
    s.open("/data/bearing", EN);
    assert!((arrow(&s) - 350.0).abs() < 0.5, "{}", arrow(&s));
    let _: bool = s.eval(&format!(
        "(() => {{ const w = window.__a = []; const e = document.querySelector({}); const t0 = performance.now(); \
         const read = () => {{ const m = e.getScreenCTM(); w.push((Math.atan2(m.b, m.a) * 180 / Math.PI + 360) % 360); \
         if (performance.now() - t0 < 2500) requestAnimationFrame(read); else w.done = true; }}; read(); return true; }})()",
        js_string(&at("bearing-live", ".pointer-arrow"))
    ));
    s.click("#to-10");
    s.wait_until("window.__a.done === true", 6000);
    let seen: Vec<f64> = s.eval("[...window.__a]");
    assert!((arrow(&s) - 10.0).abs() < 0.5, "{}", arrow(&s));
    assert!(
        seen.iter().all(|a| *a >= 349.0 || *a <= 11.0),
        "it went the long way: {seen:?}"
    );
    let between = seen.iter().filter(|a| **a > 351.0 || **a < 9.0).count();
    assert!(between >= 3, "{between} frames on the way");
    s.assert_clean();
}

#[test]
fn a_pointer_turns_at_once_with_reduced_motion() {
    let mut s = Session::new();
    s.reduced_motion(true);
    s.open("/data/bearing", EN);
    s.click("#to-10");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.includes('10°')",
            js_string(&at("bearing-live", ".pointer-way"))
        ),
        3000,
    );
    assert!((arrow(&s) - 10.0).abs() < 0.5, "{}", arrow(&s));
}

#[test]
fn a_pointer_follows_the_heading_and_says_its_states_once() {
    let mut s = Session::new();
    s.reduced_motion(true);
    s.open("/data/bearing", EN);
    let turn = at("bearing-live", ".pointer-turn");
    assert_eq!(s.text(&turn), "North is up");
    s.click("#to-10");
    s.click("#look-90");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent === '80° to the left'",
            js_string(&turn)
        ),
        3000,
    );
    assert!((arrow(&s) - 280.0).abs() < 0.5, "{}", arrow(&s));
    let main = at("bearing-live", ".pointer-main");
    let said = at("bearing-live", "[role=status]");
    s.sleep_ms(1300);
    assert_eq!(s.text(&said), "", "a new direction is not said");
    s.click("#arrive");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent === 'Target: Arrived'",
            js_string(&said)
        ),
        4000,
    );
    assert_eq!(s.text(&at("bearing-live", ".pointer-state")), "Arrived");
    assert_eq!(s.text(&at("bearing-live", ".pointer-far")), "2 m");
    s.click("#lose");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.includes('Own position unknown')",
            js_string(&main)
        ),
        3000,
    );
    s.assert_clean();
}

#[test]
fn a_pointer_keeps_its_words_inside() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::desktop()] {
        for lang in ["en", "de"] {
            s.open("/data/bearing", view.lang(lang));
            for part in [
                ".pointer-way",
                ".pointer-far",
                ".pointer-state",
                ".pointer-dial",
            ] {
                let out = sticks_out(&s, part, ".pointer");
                assert!(out < 0.5, "{part} {out} at {} {lang}", view.width);
            }
        }
    }
}

#[test]
fn the_twins_draw_the_same() {
    let mut s = Session::new();
    let read = |s: &Session, state: &str| -> Vec<Vec<f64>> {
        s.eval(&format!(
            "(() => {{ const e = document.querySelector({}); e.querySelectorAll('.pointer').forEach(p => p.style.width = '330px'); \
             return [...e.querySelectorAll('.pointer > *, .pointer-words > *')].map(e => e.getBoundingClientRect()) \
             .map(r => [Math.round(r.width), Math.round(r.height)]); }})()",
            js_string(&format!("[data-state='{state}']"))
        ))
    };
    // Where the tip of the arrow is on its dial, in hundredths of it: up and to the right.
    let tip = |s: &Session| -> (f64, f64) {
        s.eval(&format!(
            "(() => {{ const g = document.querySelector({}); const svg = g.ownerSVGElement; \
             const p = new DOMPoint(50, 10).matrixTransform(g.getScreenCTM()).matrixTransform(svg.getScreenCTM().inverse()); \
             return [Math.round(p.x), Math.round(p.y)]; }})()",
            js_string(&at("bearing", ".pointer-arrow"))
        ))
    };
    s.open("/data/bearing", EN);
    assert_eq!(tip(&s), (77.0, 20.0));
    s.open_page("/maud/live-charts", EN);
    assert_eq!(tip(&s), (77.0, 20.0));
    for state in ["bearing", "bearing-states"] {
        s.open("/data/bearing", EN);
        let leptos = read(&s, state);
        s.open_page("/maud/live-charts", EN);
        assert!(!leptos.is_empty());
        assert_eq!(leptos, read(&s, state), "{state}");
    }
}

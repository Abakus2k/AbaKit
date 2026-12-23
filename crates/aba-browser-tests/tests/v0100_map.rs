//! 0.10.0: the map under a ground track, the charts with one cursor and the scrubber, in headless
//! Chrome under the production CSP. The Leptos pages are in `pages/tools.rs` of the gallery, the
//! maud twin of the map stands on `/maud/tools`; the map tiles come from the test server.

use aba_browser_tests::{Session, View, js_string};

const EN: View = View::phone().lang("en");
const PALETTES: [&str; 5] = ["aba", "ember", "ocean", "plum", "contrast"];
const PAGES: [&str; 3] = ["/data/track-map", "/data/chart-cursor", "/data/scrubber"];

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
    let small = sizes.iter().any(|(w, h)| *w < 44.0 || *h < 43.9);
    assert!(!small, "{selector}: {sizes:?}");
}

// ---- the map under a ground track -------------------------------------------------------------

/// The points the origin's cross and the scale say: `[x, y, metres]`.
fn drawn(s: &Session, state: &str) -> (String, String) {
    (
        s.attr(&at(state, ".track-origin"), "d").unwrap_or_default(),
        s.text(&at(state, ".track-plot text:last-of-type")),
    )
}

/// Waits until the plot is drawn in the size it was measured at. The first picture has the size of the
/// server's, and what a test reads from it is somewhere else a moment later.
fn measured(s: &Session, state: &str) {
    s.wait_until(
        &format!(
            "(p => p.clientWidth === p.querySelector('svg').viewBox.baseVal.width)(document.querySelector({}))",
            js_string(&at(state, ".track-plot"))
        ),
        5000,
    );
}

fn changed(state: &str, d: &str) -> String {
    format!(
        "document.querySelector({}).getAttribute('d') !== {}",
        js_string(&at(state, ".track-origin")),
        js_string(d)
    )
}

#[test]
fn a_map_shows_its_tiles_where_they_are_and_names_its_source() {
    let mut s = Session::new();
    s.open("/data/track-map", EN);
    let tiles: Vec<(String, f64)> = s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => [e.getAttribute('href'), e.getBoundingClientRect().width])",
        js_string(&at("track-map", ".track-tile"))
    ));
    assert!((2..=16).contains(&tiles.len()), "{tiles:?}");
    assert!(tiles.iter().all(|(href, _)| href.starts_with("/tiles/")));
    // A tile is about as large as it was drawn: its writing can be read.
    assert!(
        tiles.iter().all(|(_, w)| (150.0..500.0).contains(w)),
        "{tiles:?}"
    );
    let credit = at("track-map", ".track-credit a");
    assert_eq!(s.text(&credit), "Map: drawn by the test server");
    // Pixels of a tile under the plot, which is nothing but its colour where one is missing.
    s.screenshot("track-map");
    assert!(!s.exists(&at("track-map-none", ".track-tile")));
    s.assert_clean();
}

#[test]
fn a_finger_and_the_mouse_move_the_map_and_a_button_puts_it_back() {
    let mut s = Session::new();
    s.open("/data/track-map", EN);
    let plot = at("track-map", ".track-plot");
    measured(&s, "track-map");
    let (first, scale) = drawn(&s, "track-map");
    s.drag(&at("track-map", ".track-plot > svg"), 60.0, 40.0);
    s.wait_until(&changed("track-map", &first), 3000);
    let (moved, same) = drawn(&s, "track-map");
    assert_eq!(scale, same, "a drag does not zoom");
    // Real fingers: one moves it and the page stays, two apart zoom in.
    let (x, y) = s.middle(&plot);
    let page: f64 = s.eval("scrollY");
    s.touch(0, &[(x, y)]);
    for k in 1..=5 {
        s.touch(1, &[(x, y - 14.0 * f64::from(k))]);
    }
    s.touch(1, &[]);
    s.wait_until(&changed("track-map", &moved), 3000);
    assert_eq!(s.eval::<f64>("scrollY"), page, "the page did not scroll");
    let (at_rest, _) = drawn(&s, "track-map");
    s.touch(0, &[(x - 20.0, y)]);
    s.touch(1, &[(x - 20.0, y), (x + 20.0, y)]);
    for k in 1..=6 {
        let d = 20.0 + 15.0 * f64::from(k);
        s.touch(2, &[(x - d, y), (x + d, y)]);
    }
    s.touch(2, &[]);
    s.wait_until(&changed("track-map", &at_rest), 3000);
    let (_, near) = drawn(&s, "track-map");
    assert_ne!(near, scale, "two fingers apart zoom in");
    s.screenshot("track-map-moved");
    s.click(&at("track-map", ".icon-btn[aria-label='Show everything']"));
    // The fingers left it somewhere else already, so wait for where it started, not for a change.
    s.wait_until(&format!("!({})", changed("track-map", &first)), 3000);
    assert_eq!(drawn(&s, "track-map"), (first, scale));
    s.assert_clean();
}

#[test]
fn the_keys_move_and_zoom_the_map() {
    let mut s = Session::new();
    s.open("/data/track-map", EN);
    let plot = at("track-map", ".track-plot");
    let node = s.ax_of(&plot);
    assert_eq!(
        (node.role.as_str(), node.name.as_str()),
        ("group", "On a map")
    );
    s.focus(&plot);
    measured(&s, "track-map");
    let first = drawn(&s, "track-map");
    s.press("ArrowRight");
    s.wait_until(&changed("track-map", &first.0), 3000);
    let right = drawn(&s, "track-map");
    s.press("+");
    s.wait_until(&changed("track-map", &right.0), 3000);
    assert_ne!(drawn(&s, "track-map").1, first.1);
    s.press("0");
    s.wait_until(&format!("!({})", changed("track-map", &first.0)), 3000);
    assert_eq!(drawn(&s, "track-map"), first);
    assert_target(&s, &at("track-map", ".track-zoom .icon-btn"));
}

#[test]
fn a_missing_tile_is_plain_ground_and_a_growing_track_keeps_its_tiles() {
    let mut s = Session::new();
    s.open("/data/track-map", EN);
    // Nothing broken is drawn and nothing is said in the console.
    s.sleep_ms(500);
    s.assert_clean();
    // A plot that was moved stands still while the track grows, so every tile it has stays in it.
    s.focus(&at("track-map-live", ".track-plot"));
    s.press("ArrowRight");
    s.sleep_ms(300);
    let _: bool = s.eval(&format!(
        "(() => {{ window.__tile = document.querySelector({}); return true; }})()",
        js_string(&at("track-map-live", ".track-tile"))
    ));
    let points = "Number(document.querySelector('[data-points]').dataset.points)";
    let before: u32 = s.eval(points);
    s.wait_until(&format!("{points} > {}", before + 2), 5000);
    // The tile is the same element: nothing is loaded again for a new point.
    let kept: bool = s.eval("document.contains(window.__tile)");
    assert!(kept);
}

#[test]
fn the_maud_twin_draws_the_same_map() {
    let mut s = Session::new();
    s.open_page("/maud/tools", EN);
    assert!(s.exists(&at("track-map", ".track-tile")));
    assert_eq!(
        s.text(&at("track-map", ".track-credit")),
        "Map: drawn by the test server"
    );
    s.assert_clean();
}

// ---- charts with one cursor -------------------------------------------------------------------

/// The times all the charts of the first state say.
fn times(s: &Session) -> Vec<String> {
    s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => e.textContent)",
        js_string(&at("chart-cursor", ".chart-at-time"))
    ))
}

fn values(s: &Session) -> Vec<String> {
    s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => e.textContent)",
        js_string(&at("chart-cursor", ".chart-at-value"))
    ))
}

const CURSOR: &str = "document.querySelector('[data-cursor]').dataset.cursor";

#[test]
fn pointing_at_one_chart_reads_them_all_and_moves_nothing() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::desktop()] {
        s.open("/data/chart-cursor", view.lang("en"));
        let boxes = "JSON.stringify([...document.querySelectorAll(\"[data-state='chart-cursor'] :is(figure, .chart-plot, [data-cursor])\")].map(e => { const r = e.getBoundingClientRect(); return [r.top + scrollY, r.height, r.width].map(Math.round); }))";
        let newest = times(&s);
        assert_eq!(newest.len(), 2);
        let plot = at("chart-cursor", "figure:nth-of-type(1) .chart-plot");
        let (x, y) = s.middle(&plot);
        let before: String = s.eval(boxes);
        s.move_mouse(x, y);
        s.wait_until(&format!("{CURSOR} !== ''"), 3000);
        let read = times(&s);
        assert_eq!(read[0], read[1], "one second in both");
        assert_ne!(read, newest);
        assert_eq!(
            s.count(&at("chart-cursor", ".chart-cursor")),
            2,
            "a line in both"
        );
        // The line stands under the mouse.
        let line: f64 = s.eval(
            "(r => r.left + r.width / 2)(document.querySelector('.chart-cursor').getBoundingClientRect())",
        );
        assert!((line - x).abs() < 2.0, "{line} {x}");
        assert_eq!(s.eval::<String>(boxes), before, "something moved");
        s.move_mouse(2.0, 2.0);
        s.wait_until(&format!("{CURSOR} === ''"), 3000);
        assert_eq!(times(&s), newest);
    }
    s.assert_clean();
}

#[test]
fn a_hole_has_no_value_at_the_cursor() {
    let mut s = Session::new();
    s.open("/data/chart-cursor", EN);
    let plot = at("chart-cursor", "figure:nth-of-type(2) .chart-plot");
    let (x, y) = s.middle(&plot);
    let width: f64 = s.eval(&format!(
        "document.querySelector({}).getBoundingClientRect().width",
        js_string(&plot)
    ));
    // 115 of 300 seconds is in the hole of the second chart alone.
    s.move_mouse(x + width * (115.0 / 300.0 - 0.5), y);
    s.wait_until(&format!("{CURSOR} !== ''"), 3000);
    let now = values(&s);
    assert_eq!(now.len(), 3);
    assert!(now[0].ends_with(" m") && now[1].ends_with(" m"), "{now:?}");
    assert!(!now[2].contains("m/s"), "{now:?}");
}

#[test]
fn the_keys_read_and_zoom_both_charts_and_a_reader_hears_the_values() {
    let mut s = Session::new();
    s.open("/data/chart-cursor", EN);
    let chart = at("chart-cursor", "figure:nth-of-type(1)");
    s.focus(&chart);
    s.press("Home");
    s.wait_until(&format!("{CURSOR} === '0.0'"), 3000);
    s.press("ArrowRight");
    s.wait_until(&format!("{CURSOR} === '3.0'"), 3000);
    s.press("Shift+ArrowRight");
    s.wait_until(&format!("{CURSOR} === '33.0'"), 3000);
    let said = s.text(&at("chart-cursor", "figure:nth-of-type(1) [role=status]"));
    assert!(
        said.contains("0:33") && said.contains("Measured") && said.contains("Estimate"),
        "{said}"
    );
    let range = at("chart-cursor", ".chart-zoom-range");
    assert_eq!(s.text(&range), "0:00 to 5:00");
    s.press("+");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent !== '0:00 to 5:00'",
            js_string(&range)
        ),
        3000,
    );
    // The mark at 3:40 is outside now, in both charts the axis is the same.
    let axes: Vec<String> = s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => e.textContent)",
        js_string(&at("chart-cursor", ".chart-x"))
    ));
    assert_eq!(axes[0], axes[1]);
    s.screenshot("chart-cursor-zoomed");
    s.press("Escape");
    s.wait_until(&format!("{CURSOR} === ''"), 3000);
    s.press("0");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent === '0:00 to 5:00'",
            js_string(&range)
        ),
        3000,
    );
    s.assert_clean();
}

#[test]
fn fingers_read_zoom_and_scroll() {
    let mut s = Session::new();
    s.open("/data/chart-cursor", EN);
    let plot = at("chart-cursor", "figure:nth-of-type(1) .chart-plot");
    let (x, y) = s.middle(&plot);
    // Sideways: the values are read, and stay when the finger is gone.
    s.touch(0, &[(x - 60.0, y)]);
    for k in 1..=6 {
        s.touch(1, &[(x - 60.0 + 15.0 * f64::from(k), y)]);
    }
    s.touch(1, &[]);
    s.wait_until(&format!("Number({CURSOR}) > 150"), 3000);
    // Two fingers apart: a shorter time in both.
    s.touch(0, &[(x - 20.0, y)]);
    s.touch(1, &[(x - 20.0, y), (x + 20.0, y)]);
    for k in 1..=4 {
        let d = 20.0 + 15.0 * f64::from(k);
        s.touch(2, &[(x - d, y), (x + d, y)]);
    }
    s.touch(2, &[]);
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent !== '0:00 to 5:00'",
            js_string(&at("chart-cursor", ".chart-zoom-range"))
        ),
        3000,
    );
    // Up: the page scrolls.
    let (x, y) = s.middle(&plot);
    let before: f64 = s.eval("scrollY");
    s.touch(0, &[(x, y)]);
    for k in 1..=10 {
        s.touch(1, &[(x, y - 15.0 * f64::from(k))]);
    }
    s.touch(1, &[]);
    s.wait_until(&format!("Math.abs(scrollY - {before}) > 40"), 3000);
    assert_target(&s, &at("chart-cursor", ".chart-zoom .icon-btn"));
    s.assert_clean();
}

#[test]
fn a_chart_that_grows_stays_smooth_with_a_cursor_on_it() {
    let secs: u64 = std::env::var("ABA_SOAK_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(10);
    let mut s = Session::new();
    s.open("/data/chart-cursor-long", EN);
    let (x, y) = s.middle(".chart-plot");
    s.move_mouse(x, y);
    s.wait_for(".chart-cursor", 3000);
    s.slow_down(6.0);
    s.sleep_ms(1500);
    // The pointer goes to and fro over the plot all the time, once a frame.
    let _: bool = s.eval(&format!(
        "(() => {{ const w = window.__w = {{ frames: [], long: [], on: true, last: performance.now() }}; \
         const plot = document.querySelector('.chart-plot'); \
         new PerformanceObserver(l => l.getEntries().forEach(e => w.long.push(e.duration))).observe({{ type: 'longtask' }}); \
         const read = () => {{ const now = performance.now(); w.frames.push(now - w.last); w.last = now; \
           plot.dispatchEvent(new PointerEvent('pointermove', {{ bubbles: true, pointerType: 'mouse', clientX: {x} + 80 * Math.sin(now / 500), clientY: {y} }})); \
           if (w.on) requestAnimationFrame(read); }}; \
         requestAnimationFrame(read); return true; }})()"
    ));
    s.sleep_ms(secs * 1000);
    let m: Vec<f64> = s.eval(
        "(() => { const w = window.__w; w.on = false; const f = w.frames.slice(1).sort((a, b) => a - b); \
         const at = q => f[Math.floor((f.length - 1) * q)] || 0; \
         return [f.length, at(0.5), at(0.95), at(0.99), f[f.length - 1], w.long.length, Math.max(0, ...w.long)]; })()",
    );
    eprintln!(
        "two live charts with a moving cursor, processor / 6, {secs} s: {} frames, median {:.1} ms, 95 % {:.1} ms, 99 % {:.1} ms, longest {:.1} ms; {} long tasks (longest {:.0} ms)",
        m[0], m[1], m[2], m[3], m[4], m[5], m[6]
    );
    // Generous: the suite shares its processor. The numbers of a quiet run are in docs/charts.md.
    assert!(m[1] < 80.0 && m[6] < 500.0, "{m:?}");
}

// ---- scrubber ---------------------------------------------------------------------------------

#[test]
fn a_scrubber_goes_by_keys_and_from_event_to_event() {
    let mut s = Session::new();
    s.open("/data/scrubber", EN);
    let slider = at("scrubber", "input[type=range]");
    let is = |want: &str| {
        format!(
            "document.querySelector({}).textContent === {}",
            js_string(&at("scrubber", ".slider-value")),
            js_string(want)
        )
    };
    assert_eq!(s.text(&at("scrubber", ".slider-value")), "0:45");
    let node = s.ax_of(&slider);
    assert_eq!(
        (node.role.as_str(), node.name.as_str()),
        ("slider", "Position")
    );
    s.focus(&slider);
    s.press("ArrowRight");
    s.wait_until(&is("0:46"), 3000);
    s.click(&at("scrubber", ".icon-btn[aria-label='Next event']"));
    s.wait_until(&is("3:40"), 3000);
    assert_eq!(
        s.attr(&slider, "aria-valuetext").as_deref(),
        Some("3:40, Valve open")
    );
    let back = at("scrubber", ".icon-btn[aria-label='Previous event']");
    s.click(&back);
    s.wait_until(&is("0:20"), 3000);
    s.click(&back);
    s.wait_until(&is("0:12"), 3000);
    assert_eq!(s.attr(&back, "aria-disabled").as_deref(), Some("true"));
    s.assert_clean();
}

#[test]
fn a_part_is_selected_from_here_to_here() {
    let mut s = Session::new();
    s.open("/data/scrubber", EN);
    let part = |want: &str| {
        format!(
            "document.querySelector('[data-part]').dataset.part === {}",
            js_string(want)
        )
    };
    let click = |name: &str| {
        let _: bool = s.eval(&format!(
            "(() => {{ [...document.querySelectorAll({})].find(b => b.textContent === {}).click(); return true; }})()",
            js_string(&at("scrubber", ".btn")),
            js_string(name)
        ));
    };
    click("Start here");
    s.wait_until(&part("Some((45.0, 220.0))"), 3000);
    s.focus(&at("scrubber", "input[type=range]"));
    s.press("End");
    click("End here");
    s.wait_until(&part("Some((45.0, 300.0))"), 3000);
    assert_eq!(
        s.text(&at("scrubber", ".scrub-range")),
        "Selected: 0:45 to 5:00"
    );
    s.click(&at(
        "scrubber",
        ".icon-btn[aria-label='Clear the selection']",
    ));
    s.wait_until(&part("None"), 3000);
    assert!(!s.exists(&at("scrubber", ".scrub-band")));
    assert_target(&s, &at("scrubber", ".scrub-tools :is(.btn, .icon-btn)"));
}

#[test]
fn the_ticks_stand_over_the_thumb() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::desktop()] {
        s.open("/data/scrubber", view.lang("en"));
        // The tick of the zero in the middle, and the one at the very end.
        let off: Vec<f64> = s.eval(
            "(() => { const mid = e => { const r = e.getBoundingClientRect(); return r.left + r.width / 2; }; \
             const one = document.querySelector(\"[data-state='scrubber']\"); \
             const ticks = one.querySelectorAll('.chart-mark'); const input = one.querySelector('input').getBoundingClientRect(); \
             const fine = document.querySelector(\"[data-state='scrubber-fine']\"); \
             return [mid(ticks[ticks.length - 1]) - (input.right - 8), mid(fine.querySelector('.chart-mark')) - mid(fine.querySelector('input'))]; })()",
        );
        assert!(
            off.iter().all(|d| d.abs() < 1.5),
            "{off:?} at {}",
            view.width
        );
        // No name leaves the scrubber or meets another one.
        let met: usize = s.eval(
            "(() => { const all = [...document.querySelectorAll(\"[data-state='scrubber'] .chart-note\")].map(e => e.getBoundingClientRect()); let n = 0; \
             all.forEach((a, i) => { if (a.left < 0 || a.right > innerWidth) n++; all.slice(i + 1).forEach(b => { if (a.left < b.right && b.left < a.right && a.top < b.bottom - 2 && b.top < a.bottom - 2) n++; }); }); return n; })()",
        );
        assert_eq!(met, 0, "at {}", view.width);
    }
}

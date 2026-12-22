//! 0.11.0: what the ground track got: named areas and their key, a cloud of dots, moving marks,
//! arrows at the edge and tiles that are asked for again, in headless Chrome under the production
//! CSP. The Leptos pages are in `pages/v0110_track.rs` of the gallery, the maud twin stands on
//! `/maud/v0110-track`.

use std::time::{Duration, Instant};

use aba_browser_tests::server::flaky_asks;
use aba_browser_tests::{Session, View, js_string};

const EN: View = View::phone().lang("en");
const PAGE: &str = "/data/ground-track-areas";

fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

/// What JavaScript says of every element `selector` finds, `e` being the element.
fn each<T: serde::de::DeserializeOwned>(s: &Session, selector: &str, value: &str) -> Vec<T> {
    s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => {value})",
        js_string(selector)
    ))
}

/// How many elements of the drawing of `state` reach out of it.
fn outside(s: &Session, state: &str, selector: &str) -> usize {
    s.eval(&format!(
        "(() => {{ const svg = document.querySelector({svg}).getBoundingClientRect(); \
         return [...document.querySelectorAll({all})].filter(e => {{ const r = e.getBoundingClientRect(); \
         return r.left < svg.left - 1 || r.right > svg.right + 1 || r.top < svg.top - 1 || r.bottom > svg.bottom + 1; }}).length; }})()",
        svg = js_string(&at(state, ".track-plot > svg")),
        all = js_string(&at(state, selector)),
    ))
}

/// The pairs of names in the drawing that overlap, among those `selector` finds.
fn names_that_meet(s: &Session, selector: &str) -> Vec<String> {
    s.eval(&format!(
        "(() => {{ const all = [...document.querySelectorAll({})]; const out = []; \
         all.forEach((a, i) => all.slice(i + 1).forEach(b => {{ const p = a.getBoundingClientRect(), q = b.getBoundingClientRect(); \
         if (p.left < q.right - 1 && q.left < p.right - 1 && p.top < q.bottom - 3 && q.top < p.bottom - 3) out.push(a.textContent + ' / ' + b.textContent); }})); \
         return out; }})()",
        js_string(selector)
    ))
}

#[test]
fn the_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    for page in [PAGE, "/data/ground-track-map-marks"] {
        s.check_page(page);
    }
}

#[test]
fn areas_are_drawn_inside_the_picture_and_named_in_a_key() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::desktop()] {
        s.open(PAGE, view.lang("en"));
        let plot = at("track-areas", ".track-plot > svg > .track-area");
        assert_eq!(s.count(&plot), 4);
        assert_eq!(outside(&s, "track-areas", ".track-plot .track-area"), 0);
        assert_eq!(outside(&s, "track-areas", ".track-dots"), 0);
        let names: Vec<String> = each(&s, &at("track-areas", ".track-key-item"), "e.innerText");
        assert_eq!(names.len(), 4);
        assert!(
            names[0].contains("Likely") && names[3].contains("(old)"),
            "{names:?}"
        );
        // The key's sample is drawn like the area it names, and the three strokes differ
        // without any colour.
        let look = "(c => c.strokeWidth + '|' + c.strokeDasharray)(getComputedStyle(e))";
        let drawn: Vec<String> = each(&s, &plot, look);
        let sample: Vec<String> = each(&s, &at("track-areas", ".track-key-sample path"), look);
        assert_eq!(drawn, sample);
        let kinds: std::collections::HashSet<_> = drawn.iter().collect();
        assert_eq!(kinds.len(), 3, "{drawn:?}");
        let dim: Vec<f64> = each(&s, &plot, "Number(getComputedStyle(e).opacity)");
        assert!(
            dim[3] < 0.6 && dim[..3].iter().all(|o| *o == 1.0),
            "{dim:?}"
        );
        let summary = s.text(&at("track-areas", "p.sr-only"));
        for part in ["Area Likely:", "Area Early estimate (old):", "300 dots."] {
            assert!(summary.contains(part), "{summary}");
        }
        s.screenshot(&format!("track-areas-{}", view.width));
    }
    s.assert_clean();
}

#[test]
fn three_hundred_dots_are_one_element_and_six_areas_are_drawn_at_most() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    let dots = at("track-areas-live", ".track-dots");
    let count = "(e.getAttribute('d').match(/M/g) || []).length";
    assert_eq!(each::<u32>(&s, &dots, count), [40]);
    s.click("#more-dots");
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('d').split('M').length === 301",
            js_string(&dots)
        ),
        3000,
    );
    assert_eq!(s.count(&dots), 1);
    let areas = at("track-areas-live", ".track-plot > svg > .track-area");
    assert_eq!(s.count(&areas), 1);
    s.click("#all-areas");
    s.wait_until(
        &format!(
            "document.querySelectorAll({}).length === 6",
            js_string(&areas)
        ),
        3000,
    );
    assert_eq!(s.count(&at("track-areas-live", ".track-key-item")), 6);
    s.click("#no-areas");
    s.wait_until(
        &format!(
            "!document.querySelector({})",
            js_string(&at("track-areas-live", ".track-key"))
        ),
        3000,
    );
    assert_eq!(s.count(&areas), 0);
    assert!(
        !s.text(&at("track-areas-live", "p.sr-only"))
            .contains("Area")
    );
    s.assert_clean();
}

#[test]
fn moving_marks_point_along_their_course_and_a_far_one_shows_at_the_edge() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::desktop()] {
        s.open(PAGE, view.lang("en"));
        let marks = at("track-moving", ".track-marker.moving");
        let drawn: Vec<(String, String, String)> = each(
            &s,
            &marks,
            "[e.getAttribute('transform'), e.getAttribute('d'), e.getAttribute('class')]",
        );
        assert_eq!(drawn.len(), 4, "{drawn:?}");
        let arrow = drawn
            .iter()
            .find(|m| m.0.ends_with("rotate(70)"))
            .expect("a course");
        let plain: Vec<_> = drawn.iter().filter(|m| !m.0.contains("rotate")).collect();
        assert_eq!(plain.len(), 1, "one without a course: {drawn:?}");
        assert_ne!(plain[0].1, arrow.1, "another shape");
        let old: Vec<f64> = each(
            &s,
            &at("track-moving", ".track-marker.old"),
            "Number(getComputedStyle(e).opacity)",
        );
        assert!(old.len() == 1 && old[0] < 0.7, "{old:?}");

        // The three far ones do not shrink the picture: the circle of 100 m is a good part of
        // it. Each has its arrow inside, pointing its way.
        let doubt: f64 = s.eval(&format!(
            "document.querySelector({}).getBoundingClientRect().width / document.querySelector({}).getBoundingClientRect().width",
            js_string(&at("track-moving", ".track-doubt")),
            js_string(&at("track-moving", ".track-plot > svg")),
        ));
        assert!(doubt > 0.25, "{doubt}");
        assert_eq!(s.count(&at("track-moving", ".track-edge")), 3);
        assert_eq!(outside(&s, "track-moving", ".track-edge"), 0);
        assert_eq!(outside(&s, "track-moving", ".track-name"), 0);
        let names: Vec<String> = each(&s, &at("track-moving", "text.track-name"), "e.textContent");
        assert!(
            names.iter().any(|n| n.ends_with(" km")),
            "a distance at the edge: {names:?}"
        );
        let met = names_that_meet(&s, &at("track-moving", "text.track-name"));
        assert!(met.is_empty(), "{met:?}");
        // Of the two that fly side by side, not both are named where there is no room.
        let summary = s.text(&at("track-moving", "p.sr-only"));
        assert!(
            summary.ends_with(
                "7 moving marks. 2 of them old. Circle of doubt: 100 m around a place at Base."
            ),
            "{summary}"
        );
        s.assert_no_overflow();
        s.screenshot(&format!("track-moving-{}", view.width));
    }
    assert_eq!(outside(&s, "track-areas-narrow", ".track-edge"), 0);
    s.assert_clean();
}

#[test]
fn the_strokes_stay_apart_in_forced_colours_and_in_the_legible_look() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    let plot = at("track-areas", ".track-plot > svg > .track-area");
    let look = "(c => c.strokeWidth + '|' + c.strokeDasharray)(getComputedStyle(e))";
    let plain: Vec<String> = each(&s, &plot, look);
    s.forced_colors(true);
    assert_eq!(each::<String>(&s, &plot, look), plain);
    let colours: Vec<String> = each(&s, &plot, "getComputedStyle(e).stroke");
    let text: String = s.eval("(() => { const p = document.createElement('p'); p.style.color = 'CanvasText'; document.body.append(p); const c = getComputedStyle(p).color; p.remove(); return c; })()");
    assert!(colours.iter().all(|c| *c == text), "{colours:?} {text}");
    s.screenshot("track-areas-forced");
    s.forced_colors(false);
    let widths = "parseFloat(getComputedStyle(e).strokeWidth)";
    let before: Vec<f64> = each(&s, &plot, widths);
    let _: bool =
        s.eval("(() => { document.documentElement.classList.add('legible'); return true; })()");
    let after: Vec<f64> = each(&s, &plot, widths);
    assert!(
        before.iter().zip(&after).all(|(b, a)| a > b),
        "{before:?} {after:?}"
    );
    s.screenshot("track-areas-legible");
    s.assert_no_overflow();
    s.assert_clean();
}

/// A feed faster than anyone can look: the plot is drawn a few times, and the last point is in it.
#[test]
fn a_fast_feed_draws_the_plot_a_few_times_and_ends_with_the_newest_point() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    let path = at("track-fed", ".track-path");
    let _: bool = s.eval(&format!(
        "(() => {{ window.__drawn = new Set(); new MutationObserver(() => {{ \
         const d = document.querySelector({path}); if (d) window.__drawn.add(d.getAttribute('d')); }}) \
         .observe(document.querySelector({state}), {{ childList: true, attributes: true, subtree: true }}); return true; }})()",
        path = js_string(&path),
        state = js_string("[data-state='track-fed']"),
    ));
    s.click("#feed-track");
    s.wait_until(
        "document.getElementById('fed-points').dataset.points === '41'",
        5000,
    );
    s.sleep_ms(500);
    let drawn: u32 = s.eval("window.__drawn.size");
    assert!(
        (1..=12).contains(&drawn),
        "drawn {drawn} times for 40 points"
    );
    // The newest point's dot is at the end of the line.
    let at_end: bool = s.eval(&format!(
        "(() => {{ const d = document.querySelector({}).getAttribute('d').split(/[ML ]+/).filter(Boolean).map(Number); \
         const head = document.querySelector({}); \
         return Math.abs(d[d.length - 2] - head.getAttribute('cx')) < 1 && Math.abs(d[d.length - 1] - head.getAttribute('cy')) < 1; }})()",
        js_string(&path),
        js_string(&at("track-fed", ".track-head"))
    ));
    assert!(at_end);
    s.assert_clean();
}

#[test]
fn the_maud_twin_draws_the_same_areas_dots_and_marks() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    let what = |s: &Session| -> (Vec<String>, Vec<String>, Vec<String>, String) {
        (
            each(
                s,
                &at("track-areas", ".track-plot > svg > path[class]"),
                "e.getAttribute('class')",
            ),
            each(
                s,
                &at("track-areas", ".track-key-item"),
                "e.textContent.trim()",
            ),
            each(
                s,
                &at("track-moving", ".track-marker"),
                "e.getAttribute('class')",
            ),
            s.text(&at("track-areas", "p.sr-only")),
        )
    };
    let leptos = what(&s);
    s.open_page("/maud/v0110-track", EN);
    let maud = what(&s);
    assert_eq!(maud.0, leptos.0);
    assert_eq!(maud.1, leptos.1);
    assert_eq!(maud.3, leptos.3);
    assert_eq!(maud.2, leptos.2);
    assert_eq!(outside(&s, "track-areas", ".track-plot .track-area"), 0);
    assert_eq!(s.count(&at("track-moving", ".track-edge")), 3);
    s.screenshot("track-maud");
    s.assert_clean();
}

/// Where the origin's cross stands, in the plot's px.
fn origin(s: &Session) -> (f64, f64) {
    let d = s
        .attr(&at("track-map-marks", ".track-origin"), "d")
        .expect("the origin");
    let mut numbers = d[1..].split_whitespace().map(|n| n.parse::<f64>());
    (
        numbers.next().expect("x").expect("a number"),
        numbers.next().expect("y").expect("a number"),
    )
}

#[test]
fn a_finger_that_was_down_when_the_origin_got_lost_is_forgotten() {
    let mut s = Session::new();
    s.open("/data/ground-track-map-marks", EN);
    let plot = at("track-map-marks", ".track-plot");
    let svg = at("track-map-marks", ".track-plot > svg");
    let toggle = "(() => { document.querySelector('#known').click(); return true; })()";
    let gone = format!("!document.querySelector({})", js_string(&svg));
    let back = format!("!!document.querySelector({})", js_string(&svg));
    let (x, y) = s.middle(&plot);
    // A finger is down on the map while the origin goes away; it comes up over nothing.
    s.touch(0, &[(x - 60.0, y - 60.0)]);
    let _: bool = s.eval(toggle);
    s.wait_until(&gone, 3000);
    s.touch(1, &[]);
    let _: bool = s.eval(toggle);
    s.wait_until(&back, 3000);
    // One finger moves the map as far as it goes, and zooms nothing.
    let ring = at("track-map-marks", ".track-ring");
    let radius = s.attr(&ring, "r");
    let (x, y) = s.middle(&plot);
    let before = origin(&s);
    s.touch(0, &[(x, y)]);
    for k in 1..=5 {
        s.touch(1, &[(x + 8.0 * f64::from(k), y)]);
    }
    s.touch(1, &[]);
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('d') !== {}",
            js_string(&at("track-map-marks", ".track-origin")),
            js_string(&format!("M{} {} m-6 0 h12 m-6 -6 v12", before.0, before.1)),
        ),
        3000,
    );
    s.sleep_ms(200);
    let after = origin(&s);
    assert!(
        (after.0 - before.0 - 40.0).abs() < 3.0 && (after.1 - before.1).abs() < 3.0,
        "{before:?} {after:?}"
    );
    assert_eq!(s.attr(&ring, "r"), radius, "nothing was zoomed");
    s.assert_clean();
}

#[test]
fn zoomed_in_the_marks_that_left_the_picture_stand_at_its_edge() {
    let mut s = Session::new();
    s.open("/data/ground-track-map-marks", EN);
    let edges = at("track-map-marks", ".track-edge");
    let zoom = at("track-map-marks", ".icon-btn[aria-label='Zoom in']");
    let before = s.count(&edges);
    for _ in 0..3 {
        s.click(&zoom);
    }
    s.wait_until(
        &format!(
            "document.querySelectorAll({}).length > {before}",
            js_string(&edges)
        ),
        3000,
    );
    assert_eq!(outside(&s, "track-map-marks", ".track-edge"), 0);
    // No arrow under the buttons.
    let under: usize = s.eval(&format!(
        "(() => {{ const b = [...document.querySelectorAll({buttons})].map(e => e.getBoundingClientRect()); \
         return [...document.querySelectorAll({edges})].filter(e => {{ const r = e.getBoundingClientRect(); const x = r.left + r.width / 2, y = r.top + r.height / 2; \
         return b.some(p => x > p.left && x < p.right && y > p.top && y < p.bottom); }}).length; }})()",
        buttons = js_string(&at("track-map-marks", ".track-zoom .icon-btn")),
        edges = js_string(&edges),
    ));
    assert_eq!(under, 0);
    s.sleep_ms(800);
    assert_eq!(
        s.count(&at("track-map-marks", ".track-tile[data-failed]")),
        0
    );
    s.screenshot("track-map-marks-near");
    s.assert_clean();
}

// ---- tiles that failed ------------------------------------------------------------------------

/// Waits until every tile was asked for `times` times.
fn asked(s: &Session, times: usize, within: Duration) -> Vec<Vec<Instant>> {
    let start = Instant::now();
    loop {
        let asks = flaky_asks(3);
        if !asks.is_empty() && asks.iter().all(|a| a.len() >= times) {
            return asks;
        }
        assert!(
            start.elapsed() < within,
            "not every tile was asked for {times} times: {:?}; {:?}",
            asks.iter().map(Vec::len).collect::<Vec<_>>(),
            s.problems()
        );
        s.sleep_ms(50);
    }
}

#[test]
fn a_tile_that_failed_is_asked_for_again_after_a_growing_wait_and_when_back_online() {
    let mut s = Session::new();
    s.open("/data/ground-track-retry", EN);
    let tiles = at("track-retry", ".track-tile");
    let failed = at("track-retry", ".track-tile[data-failed]");
    assert!(s.count(&tiles) > 0);
    asked(&s, 1, Duration::from_secs(5));
    // The third time comes about three seconds later: after one second, then after two.
    let asks = asked(&s, 3, Duration::from_secs(12));
    for tile in &asks {
        assert!(tile[1] - tile[0] >= Duration::from_millis(900), "{tile:?}");
        assert!(tile[2] - tile[1] >= Duration::from_millis(1900), "{tile:?}");
    }
    // The next would be four seconds off; back online it is at once.
    s.wait_until(
        &format!(
            "document.querySelectorAll({}).length === {}",
            js_string(&failed),
            s.count(&tiles)
        ),
        3000,
    );
    let _: bool = s.eval("(() => { dispatchEvent(new Event('online')); return true; })()");
    asked(&s, 4, Duration::from_millis(2500));
    // It loaded: nothing is left to do.
    s.wait_until(
        &format!("!document.querySelector({})", js_string(&failed)),
        3000,
    );
    s.sleep_ms(5000);
    assert!(
        flaky_asks(3).iter().all(|a| a.len() == 4),
        "a loaded tile is not asked for again: {:?}",
        flaky_asks(3).iter().map(Vec::len).collect::<Vec<_>>()
    );
    s.assert_clean();
}

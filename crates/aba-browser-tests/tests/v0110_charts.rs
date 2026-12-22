//! 0.11.0: the live chart's series that ended, its value axis and floor, charts with unlike ends
//! or windows on one cursor, the cursor put away by a finger, a pause over a buffer that drops
//! old points, a zoom that follows, and series told apart in high contrast. The page is
//! `pages/v0110_charts.rs` of the gallery.

use aba_browser_tests::{Session, View, js_string};

const EN: View = View::phone().lang("en");
const PAGE: &str = "/data/live-chart-more";

fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

/// The texts of every element `selector` finds.
fn texts(s: &Session, selector: &str) -> Vec<String> {
    s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => e.textContent)",
        js_string(selector)
    ))
}

fn zoom_button(state: &str, name: &str) -> String {
    at(
        state,
        &format!(".chart-zoom .icon-btn[aria-label='{name}']"),
    )
}

fn range(s: &Session, state: &str) -> String {
    s.text(&at(state, ".chart-zoom-range"))
}

fn wait_range(s: &Session, state: &str, want: &str) {
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent === {}",
            js_string(&at(state, ".chart-zoom-range")),
            js_string(want)
        ),
        3000,
    );
}

#[test]
fn the_page_is_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page(PAGE);
}

#[test]
fn a_series_that_ended_has_no_value_at_the_right_edge() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    // The live one alone: not the one that ended, not the one that asks for none.
    let ends = texts(&s, &at("ended", ".chart-end"));
    assert_eq!(ends.len(), 1, "{ends:?}");
    assert_eq!(
        s.attr(&at("ended", ".chart-end"), "data-s").as_deref(),
        Some("0")
    );
    // All three are still drawn and named.
    assert_eq!(s.count(&at("ended", ".chart-path")), 3);
    assert_eq!(s.count(&at("ended", ".chart-key")), 3);
    s.assert_clean();
}

#[test]
fn a_sliver_below_zero_and_a_floor_keep_the_axis_at_zero() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    let axes: Vec<Vec<String>> = s.eval(
        "[...document.querySelectorAll(\"[data-state='scale'] .chart-y\")].map(svg => [...svg.querySelectorAll('text')].map(t => t.textContent))",
    );
    assert_eq!(axes.len(), 2);
    for axis in &axes {
        assert_eq!(axis.first().map(String::as_str), Some("0"), "{axes:?}");
    }
    assert_eq!(
        axes[0].last().map(String::as_str),
        Some("1,000"),
        "{axes:?}"
    );
    // Every line stays in its plot; the value under the floor runs along its lower edge.
    let lines: Vec<(f64, f64)> = s.eval(
        "[...document.querySelectorAll(\"[data-state='scale'] .chart-path\")].map(p => [p.getBBox().y + p.getBBox().height, p.ownerSVGElement.viewBox.baseVal.height])",
    );
    assert!(lines.iter().all(|(low, high)| low <= high), "{lines:?}");
    assert!((lines[1].0 - (lines[1].1 - 8.0)).abs() < 0.1, "{lines:?}");
    // The read-out keeps the true value.
    let chart = at("scale", "figure:nth-of-type(2)");
    s.focus(&chart);
    s.press("Home");
    let value = at("scale", "figure:nth-of-type(2) .chart-at-value");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent === '\u{2212}30.0 V'",
            js_string(&value)
        ),
        3000,
    );
    s.assert_clean();
}

#[test]
fn keys_on_a_chart_that_ends_before_the_zoomed_part_do_not_stop_the_app() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    wait_range(&s, "unlike", "0:00 to 5:00");
    s.click(&zoom_button("unlike", "Zoom in"));
    wait_range(&s, "unlike", "2:30 to 5:00");
    // The first chart has nothing in this part.
    let chart = at("unlike", "figure:nth-of-type(1)");
    s.focus(&chart);
    for key in ["Home", "End", "ArrowLeft", "ArrowRight", "Shift+ArrowLeft"] {
        s.press(key);
    }
    s.sleep_ms(200);
    s.assert_clean();
    // The arrows walk the part shown, so the other chart is read from here.
    s.press("End");
    s.wait_until(
        "document.querySelector('[data-state=unlike] [data-cursor]').dataset.cursor === '299.9'",
        3000,
    );
    let values = texts(&s, &at("unlike", ".chart-at-value"));
    assert_eq!(values[0], "\u{2013}", "{values:?}");
    assert_ne!(values[1], "\u{2013}", "{values:?}");
    // The app still answers: the zoom goes back.
    s.press("0");
    wait_range(&s, "unlike", "0:00 to 5:00");
    s.assert_clean();
}

#[test]
fn a_zoom_starts_from_the_window_and_keeps_the_newest_second() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    wait_range(&s, "windowed", "9:00 to 10:00");
    let out = zoom_button("windowed", "Zoom out");
    assert_eq!(s.attr(&out, "aria-disabled"), None, "there is more");
    s.click(&zoom_button("windowed", "Zoom in"));
    wait_range(&s, "windowed", "9:30 to 10:00");
    let said = at("windowed", ".chart-zoom [role=status]");
    assert_eq!(s.text(&said), "9:30 to 10:00", "a press is heard");
    s.click(&zoom_button("windowed", "Show everything"));
    wait_range(&s, "windowed", "9:00 to 10:00");
    s.click(&out);
    wait_range(&s, "windowed", "8:00 to 10:00");
    // And by the keys, heard from the chart.
    let chart = at("windowed", "figure");
    s.focus(&chart);
    s.press("+");
    wait_range(&s, "windowed", "9:00 to 10:00");
    let heard = at("windowed", "figure [role=status]");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent === '9:00 to 10:00'",
            js_string(&heard)
        ),
        3000,
    );
    s.assert_clean();
}

#[test]
fn a_finger_puts_the_cursor_away() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::desktop()] {
        s.open(PAGE, view.lang("en"));
        let plot = at("unlike", "figure:nth-of-type(1) .chart-plot");
        let close = at("unlike", "figure:nth-of-type(1) .chart-at-close");
        let cursor = "document.querySelector('[data-state=unlike] [data-cursor]').dataset.cursor";
        let boxes = "JSON.stringify([...document.querySelectorAll(\"[data-state='unlike'] :is(figure, .chart-plot, .chart-at, [data-cursor])\")].map(e => { const r = e.getBoundingClientRect(); return [r.top + scrollY, r.height, r.width].map(Math.round); }))";
        assert!(!s.exists(&close), "nothing to put away");
        // `middle` scrolls the plot into view first.
        let (x, y) = s.middle(&plot);
        let before: String = s.eval(boxes);
        // A mouse needs no button: the cursor goes when it leaves.
        s.move_mouse(x, y);
        s.wait_until(&format!("{cursor} !== ''"), 3000);
        assert!(!s.exists(&close));
        s.move_mouse(2.0, 2.0);
        s.wait_until(&format!("{cursor} === ''"), 3000);
        // A finger: what it read stays, with the button, and nothing moves.
        s.touch(0, &[(x, y)]);
        s.touch(1, &[]);
        s.wait_until(&format!("{cursor} !== ''"), 3000);
        s.wait_for(&close, 3000);
        assert_eq!(s.eval::<String>(boxes), before, "something moved");
        let size: (f64, f64) = s.eval(&format!(
            "(r => [r.width, r.height])(document.querySelector({}).getBoundingClientRect())",
            js_string(&close)
        ));
        assert!(size.0 >= 44.0 && size.1 >= 44.0, "{size:?}");
        // No value of the row lies under it.
        let met: usize = s.eval(
            "(() => { const row = document.querySelector(\"[data-state='unlike'] .chart-at\"); const b = row.querySelector('.chart-at-close').getBoundingClientRect(); \
             return [...row.querySelectorAll('span')].filter(e => { const r = e.getBoundingClientRect(); return r.right > b.left && r.left < b.right && r.bottom > b.top && r.top < b.bottom; }).length; })()",
        );
        assert_eq!(met, 0, "at {}", view.width);
        s.screenshot(&format!("live-chart-close-{}", view.width));
        s.touch_click(&close);
        s.wait_until(&format!("{cursor} === ''"), 3000);
        assert!(!s.exists(&close));
    }
    s.assert_clean();
}

/// A second the app sets has its close button also after a mouse was there, and the focus goes to
/// the chart when the button that has it goes away.
#[test]
fn a_cursor_the_app_sets_after_a_hover_can_be_put_away_by_a_key() {
    let mut s = Session::new();
    s.open(PAGE, View::desktop().lang("en"));
    let plot = at("unlike", "figure:nth-of-type(1) .chart-plot");
    let close = at("unlike", "figure:nth-of-type(1) .chart-at-close");
    let cursor = "document.querySelector('[data-state=unlike] [data-cursor]').dataset.cursor";
    let (x, y) = s.middle(&plot);
    s.move_mouse(x, y);
    s.wait_until(&format!("{cursor} !== ''"), 3000);
    s.move_mouse(2.0, 2.0);
    s.wait_until(&format!("{cursor} === ''"), 3000);
    s.click("#read-fifty");
    s.wait_for(&close, 3000);
    s.focus(&close);
    s.press("Enter");
    s.wait_until(&format!("{cursor} === ''"), 3000);
    s.wait_until("document.activeElement.tagName === 'FIGURE'", 3000);
    s.assert_clean();
}

#[test]
fn pausing_a_chart_ends_the_following_of_the_newest_second() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    let live = zoom_button("follow", "Stay at the newest");
    s.click(&zoom_button("follow", "Zoom in"));
    s.sleep_ms(200);
    s.click(&live);
    assert_eq!(s.attr(&live, "aria-pressed").as_deref(), Some("true"));
    s.click(&at("follow", ".chart-head .icon-btn"));
    s.wait_for(&at("follow", ".chart-paused"), 3000);
    s.sleep_ms(300);
    assert_eq!(s.attr(&live, "aria-pressed").as_deref(), Some("false"));
    let still = range(&s, "follow");
    s.sleep_ms(2200);
    assert_eq!(range(&s, "follow"), still, "the part shown stands");
    let d = s
        .attr(&at("follow", ".chart-path"), "d")
        .unwrap_or_default();
    assert!(d.len() > 20, "the line is gone: '{d}'");
    s.assert_clean();
}

#[test]
fn a_finger_that_scrolls_the_page_leaves_no_cursor() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    let plot = at("unlike", "figure:nth-of-type(1) .chart-plot");
    let cursor = "document.querySelector('[data-state=unlike] [data-cursor]').dataset.cursor";
    let (x, y) = s.middle(&plot);
    let top: f64 = s.eval("scrollY");
    let _: bool = s.eval(&format!(
        "(() => {{ window.__read = false; new MutationObserver(() => {{ if ({cursor} !== '') window.__read = true; }}) \
         .observe(document.querySelector('[data-state=unlike] [data-cursor]'), {{ attributes: true }}); return true; }})()"
    ));
    s.touch(0, &[(x, y)]);
    for k in 1..=10 {
        s.touch(1, &[(x, y - 15.0 * f64::from(k))]);
    }
    s.touch(1, &[]);
    s.wait_until(&format!("Math.abs(scrollY - {top}) > 40"), 3000);
    assert!(
        s.eval::<bool>("window.__read"),
        "the touch had read a value"
    );
    s.wait_until(&format!("{cursor} === ''"), 3000);
    s.assert_clean();
}

#[test]
fn a_paused_chart_keeps_what_it_showed_when_the_old_points_go() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    let path = at("paused", ".chart-path");
    let axis = at("paused", ".chart-x");
    s.click(&at("paused", ".chart-head .icon-btn"));
    s.wait_for(&at("paused", ".chart-paused"), 3000);
    let times = s.text(&axis);
    s.click("#drop");
    // Anything that draws it again: here another width, as a phone that is turned.
    let _: bool = s.eval(
        "(() => { document.querySelector('#narrow').style.width = '280px'; return true; })()",
    );
    s.sleep_ms(700);
    let d = s.attr(&path, "d").unwrap_or_default();
    assert!(d.len() > 100, "the line is gone: '{d}'");
    assert!(d.starts_with("M0 "), "{d}");
    assert_eq!(
        s.text(&axis).chars().next(),
        times.chars().next(),
        "{times}"
    );
    // Going on it shows the new ones.
    s.click(&at("paused", ".chart-head .icon-btn"));
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.startsWith('3:')",
            js_string(&axis)
        ),
        3000,
    );
    s.assert_clean();
}

#[test]
fn a_zoom_follows_the_newest_second_when_asked() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    let live = zoom_button("follow", "Stay at the newest");
    assert_eq!(s.attr(&live, "aria-pressed").as_deref(), Some("false"));
    assert_eq!(s.attr(&live, "aria-disabled").as_deref(), Some("true"));
    s.click(&zoom_button("follow", "Zoom in"));
    s.sleep_ms(200);
    // Without it the part stays where it is.
    let still = range(&s, "follow");
    s.sleep_ms(2200);
    assert_eq!(range(&s, "follow"), still);
    s.click(&live);
    assert_eq!(s.attr(&live, "aria-pressed").as_deref(), Some("true"));
    let seconds = |text: &str| -> (u32, u32) {
        let time = |t: &str| {
            let (m, s) = t.split_once(':').expect("a time");
            m.parse::<u32>().expect("minutes") * 60 + s.parse::<u32>().expect("seconds")
        };
        let (from, to) = text.split_once(" to ").expect("a range");
        (time(from), time(to))
    };
    let first = seconds(&range(&s, "follow"));
    s.sleep_ms(3000);
    let later = seconds(&range(&s, "follow"));
    assert!(later.1 >= first.1 + 2, "{first:?} {later:?}");
    let (was, is) = (first.1 - first.0, later.1 - later.0);
    assert!(was.abs_diff(is) <= 1, "its length: {was} {is}");
    s.screenshot("live-chart-follow");
    // An earlier part ends it.
    s.click(&zoom_button("follow", "Earlier"));
    assert_eq!(s.attr(&live, "aria-pressed").as_deref(), Some("false"));
    s.assert_clean();
}

#[test]
fn series_differ_without_colour_in_high_contrast() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    let dashes = |s: &Session, what: &str| -> Vec<String> {
        s.eval(&format!(
            "[...document.querySelectorAll({})].map(e => getComputedStyle(e).strokeDasharray)",
            js_string(&at("dashes", what))
        ))
    };
    let parts = [".chart-path", ".chart-key line", ".chart-at-row line"];
    for part in parts {
        // In colour a series has the dash the app gave it and no other.
        let normal = dashes(&s, part);
        assert_eq!(normal[..3], ["none", "none", "none"], "{part}");
        assert_eq!(normal[3], "1px, 4px", "{part}");
    }
    s.forced_colors(true);
    for part in parts {
        let forced = dashes(&s, part);
        assert_eq!(forced.len(), 4, "{part}");
        assert_eq!(forced[0], "none", "{part}");
        assert_eq!(forced[3], "1px, 4px", "{part}: the app's dash stays");
        let mut unlike = forced.clone();
        unlike.sort();
        unlike.dedup();
        assert_eq!(unlike.len(), 4, "{part}: {forced:?}");
    }
    s.screenshot("live-chart-dashes-forced");
    s.assert_clean();
}

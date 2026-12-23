//! 0.12.0: the live chart that fills its box (`fill`), the chart without its title and legend
//! (`head=false`), plots as low as 40 px, in headless Chrome under the production CSP. The page is
//! `pages/v0120_fill.rs` of the gallery.

use aba_browser_tests::{Session, View};

const PAGE: &str = "/data/live-chart-fill";

fn js<T: serde::de::DeserializeOwned>(s: &Session, expression: &str) -> T {
    s.eval(expression)
}

/// Clicks by script, so the page does not scroll to a button.
fn click(s: &Session, id: &str) {
    let _: bool = js(
        s,
        &format!("(() => {{ document.getElementById('{id}').click(); return true; }})()"),
    );
}

fn set_boxes(s: &Session, height: u32, legible: bool) {
    let _: bool = js(
        s,
        &format!(
            "(() => {{ document.documentElement.classList.toggle('legible', {legible}); \
             document.querySelectorAll('.v0120-box').forEach(b => b.style.height = '{height}px'); \
             return true; }})()"
        ),
    );
}

/// Waits for two frames and the drawing that follows a changed size.
fn settle(s: &Session) {
    s.sleep_ms(350);
}

/// From now on, at every frame: the boxes of every filled figure, of the button below it and the
/// top and height of its plot, each in page coordinates.
fn watch(s: &Session) {
    let _: bool = js(
        s,
        "(() => { const w = window.__watch = { seen: [], on: true }; \
         const box = (e, all) => { const r = e.getBoundingClientRect(); \
           return (all ? [r.left + scrollX, r.top + scrollY, r.width, r.height] : [r.top + scrollY, r.height]) \
             .map(n => Math.round(n * 2)); }; \
         const read = () => { if (!w.on) return; \
           const at = JSON.stringify([...document.querySelectorAll('.v0120-box > .chart, .v0120-below')].map(e => box(e, true)) \
             .concat([...document.querySelectorAll('.v0120-box .chart-plot')].map(e => box(e, false)))); \
           if (w.seen.at(-1) !== at) w.seen.push(at); requestAnimationFrame(read); }; \
         read(); return true; })()",
    );
}

fn watched(s: &Session) -> Vec<String> {
    js(
        s,
        "(() => { window.__watch.on = false; return window.__watch.seen; })()",
    )
}

/// The height of each filled figure and of its plot (in the plot's own px), and of its drawing.
fn heights(s: &Session) -> Vec<(f64, f64, f64, f64)> {
    js(
        s,
        "[...document.querySelectorAll('.v0120-box > .chart')].map(f => { \
           const plot = f.querySelector('.chart-plot'), lines = f.querySelector('.chart-lines'); \
           return [f.getBoundingClientRect().height, plot.clientHeight, lines.viewBox.baseVal.height, \
             lines.getBoundingClientRect().height - plot.getBoundingClientRect().height]; })",
    )
}

#[test]
fn the_page_is_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page(PAGE);
}

#[test]
fn a_filled_chart_is_as_high_as_its_box_and_nothing_moves_as_data_come() {
    let mut s = Session::new();
    for view in [View::new(412), View::small_phone(), View::desktop()] {
        fills_its_box(&mut s, view, false);
    }
}

/// The same in the widest system fonts there are (a Linux desktop's DejaVu Sans; Verdana where that
/// is not installed): there the title and the word "Paused" need two lines on a small phone.
#[test]
fn nothing_moves_in_a_wide_font_either() {
    let mut s = Session::new();
    fills_its_box(&mut s, View::small_phone(), true);
}

/// Every chart of the page is as high as its box, whatever that is, and data that come and a chart
/// that is stopped move nothing.
fn fills_its_box(s: &mut Session, view: View, wide_font: bool) {
    s.open(PAGE, view.lang("en"));
    if wide_font {
        let _: bool = js(
            s,
            "(() => { const css = new CSSStyleSheet(); \
                 css.replaceSync('* { font-family: \"DejaVu Sans\", Verdana, sans-serif !important; }'); \
                 document.adoptedStyleSheets = [...document.adoptedStyleSheets, css]; return true; })()",
        );
    }
    for legible in [false, true] {
        for height in [120, 152, 160, 180, 400] {
            click(s, "fill-none");
            set_boxes(s, height, legible);
            settle(s);
            watch(s);
            s.sleep_ms(150);
            for step in ["fill-one", "fill-fifty", "fill-pause"] {
                click(s, step);
                s.sleep_ms(300);
            }
            let seen = watched(s);
            // The steps did change what the charts show: a last value per line, and stopped.
            assert_eq!(s.count(".v0120-box .chart-end"), 8);
            assert_eq!(s.count(".v0120-box .chart-paused"), 4);
            let told = format!("{height} px, {} wide, legible {legible}", view.width);
            assert_eq!(seen.len(), 1, "moved at {told}: {seen:#?}");
            for (figure, plot, drawn, over) in heights(s) {
                assert!(
                    (figure - f64::from(height)).abs() < 0.6,
                    "{figure} at {told}"
                );
                assert!(plot >= 40.0, "{plot} at {told}");
                assert!(
                    (drawn - plot).abs() <= 1.0,
                    "{drawn} drawn in {plot} at {told}"
                );
                assert!(over.abs() < 1.0, "{over} at {told}");
            }
            // With room for everything, nothing runs out of the figure; without a head also
            // in the small boxes the fill is for.
            if (152..=180).contains(&height) {
                let out: f64 = js(
                    s,
                    "Math.max(...[...document.querySelectorAll(\"[data-state^='bare-'] .chart\")].map(f => \
                           f.querySelector('.chart-grid').getBoundingClientRect().bottom - f.getBoundingClientRect().bottom))",
                );
                assert!(out <= 0.5, "{out} at {told}");
            }
            if height == 400 {
                let out: f64 = js(
                    s,
                    "Math.max(...[...document.querySelectorAll('.v0120-box > .chart')].map(f => \
                           f.querySelector('.chart-grid').getBoundingClientRect().bottom - f.getBoundingClientRect().bottom))",
                );
                assert!(out <= 0.0, "{out} at {told}");
            }
            click(s, "fill-pause");
        }
    }
    s.assert_clean();
    s.assert_no_overflow();
    s.screenshot(&format!(
        "fill-{}{}",
        view.width,
        if wide_font { "-wide" } else { "" }
    ));
}

#[test]
fn a_filled_chart_follows_a_box_that_changes_and_stays_40_px_high_in_one_too_low() {
    let mut s = Session::new();
    s.open(PAGE, View::new(412).lang("en"));
    click(&s, "fill-fifty");
    let mut before = 0.0;
    for height in [400, 200, 300] {
        set_boxes(&s, height, false);
        settle(&s);
        let (figure, plot, drawn, _) = heights(&s)[0];
        assert!(
            (figure - f64::from(height)).abs() < 0.6,
            "{figure} of {height}"
        );
        assert!((drawn - plot).abs() <= 1.0, "{drawn} drawn in {plot}");
        assert!(
            before == 0.0 || (plot - before).abs() > 50.0,
            "{plot} after {before}"
        );
        before = plot;
    }
    set_boxes(&s, 60, false);
    settle(&s);
    for (figure, plot, drawn, _) in heights(&s) {
        assert!((figure - 60.0).abs() < 0.6, "{figure}");
        assert_eq!((plot, drawn), (40.0, 40.0));
    }
    s.assert_clean();
}

#[test]
fn a_box_without_a_height_gets_the_height_asked_for_and_nothing_draws_by_itself() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::desktop()] {
        for legible in [false, true] {
            s.open(PAGE, view.lang("en"));
            set_boxes(&s, 180, legible);
            click(&s, "fill-fifty");
            settle(&s);
            let (plot, drawn): (f64, f64) = js(
                &s,
                "(() => { const f = document.querySelector(\"[data-state='natural'] .chart\"); \
                   return [f.querySelector('.chart-plot').clientHeight, \
                           f.querySelector('.chart-lines').viewBox.baseVal.height]; })()",
            );
            assert_eq!((plot, drawn), (120.0, 120.0), "legible {legible}");
            // No loop between a drawing and its measure: a page at rest is not drawn again.
            s.sleep_ms(2500);
            let _: bool = js(
                &s,
                "(() => { window.__drawn = 0; document.querySelectorAll('.chart').forEach(f => \
                   new MutationObserver(m => { window.__drawn += m.length; }) \
                     .observe(f, { subtree: true, childList: true, attributes: true, characterData: true })); \
                   return true; })()",
            );
            s.sleep_ms(1500);
            assert_eq!(js::<u32>(&s, "window.__drawn"), 0, "legible {legible}");
            s.assert_clean();
        }
    }
}

#[test]
fn a_cursor_reads_the_right_second_and_value_at_a_filled_height() {
    let mut s = Session::new();
    for legible in [false, true] {
        s.open(PAGE, View::desktop().lang("en"));
        set_boxes(&s, 180, legible);
        let _: bool = js(
            &s,
            "(() => { document.querySelector(\"[data-state='cursor']\").scrollIntoView(); return true; })()",
        );
        settle(&s);
        let (left, top, width, height): (f64, f64, f64, f64) = js(
            &s,
            "(() => { const r = document.querySelector(\"[data-state='cursor'] .chart-plot\").getBoundingClientRect(); \
               return [r.left, r.top, r.width, r.height]; })()",
        );
        s.move_mouse(left + width * 0.25, top + height * 0.5);
        s.wait_until(
            "document.querySelector(\"[data-state='cursor'] .chart-cursor\") !== null",
            3000,
        );
        let value = s.text("[data-state='cursor'] .chart-at-value");
        let time = s.text("[data-state='cursor'] .chart-at-time");
        // A pointer lands on a whole px: the second is near 25, the value that of its point.
        assert_eq!(value, "25.0 m", "legible {legible}");
        let second: f64 = time.trim_start_matches("0:").parse().expect("a second");
        assert!((second - 25.0).abs() <= 0.3, "{time}, legible {legible}");
        // The line reaches to the bottom of the plot, and the dot sits where 25 of 0 to 100 is
        // in a plot with 8 px above and below its values.
        let (line, dot, bottom, zoom): (f64, f64, f64, f64) = js(
            &s,
            "(() => { const f = document.querySelector(\"[data-state='cursor'] .chart\"); \
               const p = f.querySelector('.chart-plot'), r = p.getBoundingClientRect(); \
               const d = f.querySelector('.chart-over circle:last-of-type').getBoundingClientRect(); \
               return [f.querySelector('.chart-cursor').getBoundingClientRect().bottom, \
                       (d.top + d.bottom) / 2, r.bottom, r.height / p.clientHeight]; })()",
        );
        assert!((line - bottom).abs() < 1.5, "{line} {bottom}");
        let want = bottom - 8.0 * zoom - 0.25 * (height - 16.0 * zoom);
        assert!((dot - want).abs() < 2.0, "{dot} {want}, legible {legible}");
        s.assert_clean();
    }
}

#[test]
fn a_low_plot_keeps_its_value_labels_apart() {
    let mut s = Session::new();
    s.open(PAGE, View::small_phone().lang("en"));
    let low: Vec<(f64, f64, Vec<f64>)> = js(
        &s,
        "[...document.querySelectorAll(\"[data-state='low'] .chart\")].map(f => { \
           const labels = [...f.querySelectorAll('.chart-y text')].map(t => +t.getAttribute('y')); \
           return [f.querySelector('.chart-plot').clientHeight, f.querySelectorAll('.chart-gridline').length, labels]; })",
    );
    assert_eq!(low.len(), 2);
    for ((plot, lines, labels), height) in low.iter().zip([40.0, 60.0]) {
        assert_eq!(*plot, height);
        assert!(
            labels.len() >= 2 && *lines > labels.len() as f64,
            "{lines} lines, {labels:?}"
        );
        assert!(
            labels.windows(2).all(|p| p[0] - p[1] >= 12.0 - 0.1),
            "{labels:?}"
        );
    }
    s.assert_clean();
}

#[test]
fn a_chart_without_its_head_keeps_its_name_and_shows_that_it_stands_still() {
    let mut s = Session::new();
    s.open(PAGE, View::new(412).lang("en"));
    click(&s, "fill-fifty");
    set_boxes(&s, 180, false);
    settle(&s);
    let bare = "[data-state='bare-three']";
    let name = s.ax_of(&format!("{bare} .chart"));
    assert_eq!(name.name, "Height over the pad");
    // The grid begins at the figure's padding: the title and the legend take no room.
    let above = |s: &Session| -> f64 {
        js(
            s,
            "(() => { const f = document.querySelector(\"[data-state='bare-three'] .chart\"); \
               return f.querySelector('.chart-grid').getBoundingClientRect().top - f.getBoundingClientRect().top; })()",
        )
    };
    assert_eq!(above(&s), 13.0);
    assert_eq!(s.count(&format!("{bare} .icon-btn")), 0);
    assert_eq!(s.count(&format!("{bare} .chart-paused")), 0);
    click(&s, "fill-pause");
    settle(&s);
    assert_eq!(
        s.text(&format!("{bare} .chart-plot > .chart-paused")),
        "Paused"
    );
    assert_eq!(above(&s), 13.0);
    // In the plot's upper corner at its far side.
    let (top, right): (f64, f64) = js(
        &s,
        "(() => { const f = document.querySelector(\"[data-state='bare-three'] .chart-plot\"); \
           const p = f.getBoundingClientRect(), w = f.querySelector('.chart-paused').getBoundingClientRect(); \
           return [w.top - p.top, p.right - w.right]; })()",
    );
    assert!(
        (0.0..8.0).contains(&top) && (0.0..8.0).contains(&right),
        "{top} {right}"
    );
    s.screenshot("fill-bare-paused");
    s.assert_clean();
}

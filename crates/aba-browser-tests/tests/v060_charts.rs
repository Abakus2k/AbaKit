//! 0.6.0: the chart family on the maud gallery's pages (`/maud/charts-line`, `charts-bars`,
//! `charts-small`) in headless Chrome. No overflow at 320, 390 and 1280 px and no console error or
//! CSP violation (the script is an external file, the markup has no `style` attribute); the
//! tooltip of `/aba/aba-chart.js` on hover, on a tap and on the keys, its rows sorted high to low;
//! the legend toggle and the hover crosshair with the script off; the chart page in all ten looks
//! (screenshots under `<target>/aba-screens/`); and the harness's own check that a page load that
//! never finishes panics (T76).
//!
//! Every state is a `section[data-state]` on its page; a chart is found by its id.

use std::io::Read;
use std::net::TcpListener;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::{Duration, Instant};

use aba_browser_tests::{Session, View, WIDTHS};
use chromiumoxide::layout::Point;

const CHART_PAGES: [&str; 3] = [
    "/maud/charts-line",
    "/maud/charts-bars",
    "/maud/charts-small",
];

/// Opens a chart page and waits until it is parsed to the end with its charts on it.
fn open(s: &mut Session, path: &str, view: View) {
    s.open_page(path, view);
    s.wait_loaded("document.querySelector('.chart, .spark') !== null", 10_000);
}

/// The plot box of the chart with `id` in client pixels: `[left, top, width, height]`.
fn plot_box(s: &Session, id: &str) -> [f64; 4] {
    s.eval(&format!(
        "(() => {{ const r = document.querySelector('#{id} .chart-plot').getBoundingClientRect(); \
         return [r.left, r.top, r.width, r.height]; }})()"
    ))
}

/// Scrolls the chart with `id` into the middle of the window.
fn scroll_to(s: &Session, id: &str) {
    let _: bool = s.eval(&format!(
        "(() => {{ document.querySelector('#{id}').scrollIntoView({{ block: 'center' }}); return true; }})()"
    ));
}

/// Moves the mouse to `fraction` (0 to 1) of the plot's width and half its height.
fn hover(s: &Session, id: &str, fraction: f64) {
    scroll_to(s, id);
    let b = plot_box(s, id);
    let x = b[0] + (b[2] - 2.0) * fraction + 1.0;
    let y = b[1] + b[3] / 2.0;
    s.block_on(s.page().move_mouse(Point::new(x, y)))
        .unwrap_or_else(|e| panic!("move the mouse over {id}: {e}"));
}

/// A tap as a touch screen sends it: a `pointerdown` of type touch on the plot.
fn tap(s: &Session, id: &str, fraction: f64) {
    scroll_to(s, id);
    let b = plot_box(s, id);
    let _: bool = s.eval(&format!(
        "(() => {{ const t = document.querySelector('#{id} .chart-plot svg'); \
         t.dispatchEvent(new PointerEvent('pointerdown', {{ pointerType: 'touch', bubbles: true, \
         buttons: 1, clientX: {x}, clientY: {y} }})); return true; }})()",
        x = b[0] + b[2] * fraction,
        y = b[1] + b[3] / 2.0
    ));
}

/// Whether the tooltip of the chart with `id` is shown.
fn tip_shown(s: &Session, id: &str) -> bool {
    s.eval(&format!(
        "(() => {{ const t = document.querySelector('#{id} .chart-tip'); return !!t && !t.hidden; }})()"
    ))
}

/// The numbers of the shown tooltip's rows, in the order they stand.
fn tip_values(s: &Session, id: &str) -> Vec<f64> {
    s.eval(&format!(
        "[...document.querySelectorAll('#{id} .chart-tip .chart-tip-row .chart-tip-value')] \
         .map(v => parseFloat(v.textContent.replace(/\\u2212/g, '-').replace(',', '.')))"
    ))
}

/// The `data-i` of the hit group that shows its crosshair (`.on`), or none.
fn shown_index(s: &Session, id: &str) -> Vec<String> {
    s.eval(&format!(
        "[...document.querySelectorAll('#{id} .chart-hit.on')].map(h => h.getAttribute('data-i'))"
    ))
}

#[test]
fn the_chart_pages_fit_three_widths_and_raise_no_console_error() {
    let mut s = Session::new();
    for path in CHART_PAGES {
        for width in WIDTHS {
            open(&mut s, path, View::new(width).lang("en"));
            s.assert_clean();
            s.assert_no_overflow();
        }
    }
}

#[test]
fn the_chart_pages_fit_in_german_and_dark() {
    let mut s = Session::new();
    for path in CHART_PAGES {
        for width in WIDTHS {
            open(&mut s, path, View::new(width).dark().lang("de"));
            s.assert_clean();
            s.assert_no_overflow();
        }
    }
}

#[test]
fn the_chart_script_is_served_and_loaded_once() {
    let mut s = Session::new();
    open(&mut s, "/maud/charts-line", View::desktop().lang("en"));
    assert_eq!(s.count("script[src='/aba/aba-chart.js']"), 1);
    let served: bool = s.eval(
        "(async () => { const r = await fetch('/aba/aba-chart.js'); \
         return r.ok && (r.headers.get('content-type') || '').includes('javascript'); })()",
    );
    assert!(served, "the script is served as JavaScript");
    s.assert_clean();
}

#[test]
fn hovering_a_chart_shows_the_tooltip_with_its_rows_high_to_low() {
    let mut s = Session::new();
    open(&mut s, "/maud/charts-line", View::desktop().lang("en"));
    assert!(
        !tip_shown(&s, "line-three"),
        "no tooltip before the pointer comes"
    );
    hover(&s, "line-three", 0.5);
    s.wait_until(
        "!document.querySelector('#line-three .chart-tip').hidden",
        3_000,
    );
    let values = tip_values(&s, "line-three");
    assert_eq!(values.len(), 3, "one row per series: {values:?}");
    assert!(
        values.windows(2).all(|w| w[0] >= w[1]),
        "the rows run from high to low: {values:?}"
    );
    assert_eq!(shown_index(&s, "line-three").len(), 1, "one crosshair");
    // The tooltip stays inside its figure and is placed by custom properties.
    let inside: bool = s.eval(
        "(() => { const t = document.querySelector('#line-three .chart-tip').getBoundingClientRect(); \
         const f = document.querySelector('#line-three').getBoundingClientRect(); \
         return t.left >= f.left - 1 && t.right <= f.right + 1; })()",
    );
    assert!(inside, "the tooltip sits inside its figure");
    let placed: String = s
        .eval("document.querySelector('#line-three .chart-tip').style.getPropertyValue('--tip-x')");
    assert!(placed.ends_with("px"), "--tip-x is set: {placed:?}");
    // Moving to the far side moves the read-out to another x.
    let before = shown_index(&s, "line-three");
    hover(&s, "line-three", 0.95);
    s.wait_until(
        &format!(
            "JSON.stringify([...document.querySelectorAll('#line-three .chart-hit.on')].map(h => h.getAttribute('data-i'))) !== {}",
            aba_browser_tests::js_string(&serde_json::to_string(&before).expect("json"))
        ),
        3_000,
    );
    // Away from the chart the tooltip goes.
    s.block_on(s.page().move_mouse(Point::new(2.0, 2.0)))
        .expect("move the mouse away");
    s.wait_until(
        "document.querySelector('#line-three .chart-tip').hidden",
        3_000,
    );
    s.assert_clean();
}

#[test]
fn a_dense_axis_snaps_to_the_nearest_x() {
    let mut s = Session::new();
    open(&mut s, "/maud/charts-line", View::desktop().lang("en"));
    let last = s.count("#line-77 .chart-hit") - 1;
    assert_eq!(last, 76, "a 77-point day");
    hover(&s, "line-77", 0.0);
    s.wait_until(
        "document.querySelector('#line-77 .chart-hit.on') !== null",
        3_000,
    );
    assert_eq!(shown_index(&s, "line-77"), vec!["0".to_string()]);
    hover(&s, "line-77", 1.0);
    s.wait_until(
        "document.querySelector('#line-77 .chart-hit.on').getAttribute('data-i') === '76'",
        3_000,
    );
    assert_eq!(
        shown_index(&s, "line-77").len(),
        1,
        "one crosshair at a time"
    );
}

#[test]
fn a_tap_shows_the_tooltip_on_a_phone_and_a_tap_elsewhere_puts_it_away() {
    let mut s = Session::new();
    open(&mut s, "/maud/charts-line", View::phone().lang("en"));
    tap(&s, "line-two", 0.5);
    s.wait_until(
        "!document.querySelector('#line-two .chart-tip').hidden",
        3_000,
    );
    let values = tip_values(&s, "line-two");
    assert_eq!(values.len(), 2, "{values:?}");
    assert!(values[0] >= values[1], "high to low: {values:?}");
    // The Values table is still there for a reader without a pointer.
    assert_eq!(s.count("#line-two details.chart-values table"), 1);
    // A tap that lands elsewhere on the page puts the read-out away.
    let _: bool = s.eval(
        "(() => { document.body.dispatchEvent(new PointerEvent('pointerdown', \
         { pointerType: 'touch', bubbles: true, buttons: 1, clientX: 1, clientY: 1 })); return true; })()",
    );
    s.wait_until(
        "document.querySelector('#line-two .chart-tip').hidden",
        3_000,
    );
    s.assert_clean();
    s.assert_no_overflow();
}

#[test]
fn the_arrow_keys_step_through_the_x_values() {
    let mut s = Session::new();
    open(&mut s, "/maud/charts-line", View::desktop().lang("en"));
    let last = s.count("#line-two .chart-hit") - 1;
    assert!(last >= 2);
    scroll_to(&s, "line-two");
    s.focus("#line-two");
    s.press("ArrowRight");
    s.wait_until(
        "document.querySelector('#line-two .chart-hit.on') !== null",
        3_000,
    );
    assert_eq!(shown_index(&s, "line-two"), vec!["0".to_string()]);
    s.press("ArrowRight");
    s.wait_until(
        "document.querySelector('#line-two .chart-hit.on').getAttribute('data-i') === '1'",
        3_000,
    );
    assert!(tip_shown(&s, "line-two"));
    // The polite live region repeats the read-out.
    let spoken = s.text("#line-two .chart-live");
    assert!(!spoken.is_empty(), "the live region says the read-out");
    let values = tip_values(&s, "line-two");
    assert!(
        values.windows(2).all(|w| w[0] >= w[1]),
        "high to low: {values:?}"
    );
    s.press("End");
    s.wait_until(
        &format!(
            "document.querySelector('#line-two .chart-hit.on').getAttribute('data-i') === '{last}'"
        ),
        3_000,
    );
    s.press("ArrowRight");
    assert_eq!(
        shown_index(&s, "line-two"),
        vec![last.to_string()],
        "no step past the end"
    );
    s.press("Home");
    s.wait_until(
        "document.querySelector('#line-two .chart-hit.on').getAttribute('data-i') === '0'",
        3_000,
    );
    s.press("ArrowLeft");
    assert_eq!(
        shown_index(&s, "line-two"),
        vec!["0".to_string()],
        "no step before the start"
    );
    s.press("Escape");
    s.wait_until(
        "document.querySelector('#line-two .chart-tip').hidden",
        3_000,
    );
    assert!(shown_index(&s, "line-two").is_empty());
    s.assert_clean();
}

#[test]
fn a_legend_toggle_hides_its_line_with_the_script_off() {
    let mut s = Session::new();
    open(
        &mut s,
        "/maud/charts-line?script=off",
        View::desktop().lang("en"),
    );
    assert_eq!(
        s.count("script[src='/aba/aba-chart.js']"),
        0,
        "the script is left out"
    );
    let shown = "(() => { const g = document.querySelector('#line-two g.chart-series[data-s=\"0\"]'); \
                 return getComputedStyle(g).display !== 'none'; })()";
    scroll_to(&s, "line-two");
    assert!(s.eval::<bool>(shown), "the line shows first");
    s.click("#line-two .chart-key[data-s='0']");
    s.wait_until(&format!("!({shown})"), 3_000);
    let other: bool = s.eval(
        "getComputedStyle(document.querySelector('#line-two g.chart-series[data-s=\"1\"]')).display !== 'none'",
    );
    assert!(other, "the other line stays");
    s.click("#line-two .chart-key[data-s='0']");
    s.wait_until(shown, 3_000);
    // Hovering still draws the crosshair, by CSS alone; no tooltip without the script.
    hover(&s, "line-two", 0.5);
    s.wait_until(
        "[...document.querySelectorAll('#line-two .chart-cross')].filter(e => getComputedStyle(e).visibility === 'visible').length === 1",
        3_000,
    );
    assert!(!tip_shown(&s, "line-two"));
    s.assert_clean();
}

#[test]
fn a_page_without_a_chart_runs_the_script_without_a_problem() {
    let mut s = Session::new();
    s.open_page("/maud/data-values", View::desktop().lang("en"));
    assert_eq!(s.count("figure.chart"), 0, "the page has no chart");
    s.assert_clean();
}

#[test]
fn the_chart_page_in_all_ten_looks() {
    let mut s = Session::new();
    for palette in ["aba", "ember", "ocean", "plum", "contrast"] {
        for dark in [false, true] {
            let mut view = View::desktop().palette(palette).lang("en");
            if dark {
                view = view.dark();
            }
            open(&mut s, "/maud/charts-line", view);
            s.assert_clean();
            s.assert_no_overflow();
            s.screenshot(&format!(
                "charts-line-{palette}-{}",
                if dark { "dark" } else { "light" }
            ));
        }
    }
}

#[test]
fn forced_colours_keep_the_lines_visible() {
    let mut s = Session::new();
    s.forced_colors(true);
    open(&mut s, "/maud/charts-line", View::desktop().lang("en"));
    let stroke: String = s.eval(
        "getComputedStyle(document.querySelector('#line-two g.chart-series[data-s=\"0\"] .chart-path')).stroke",
    );
    assert!(
        stroke != "none" && !stroke.is_empty(),
        "a line has a stroke in forced colours: {stroke}"
    );
    s.assert_clean();
}

#[test]
fn a_page_load_that_never_finishes_panics_within_the_timeout_and_names_the_address() {
    // A server that accepts a connection and never answers.
    let listener = TcpListener::bind("127.0.0.1:0").expect("a local port");
    let addr = listener.local_addr().expect("its address");
    let held = std::thread::spawn(move || {
        let mut streams = Vec::new();
        listener.set_nonblocking(false).ok();
        // Accepts the browser's connections for a while and reads, never writes.
        for stream in listener.incoming().take(6).flatten() {
            let mut reader = stream.try_clone().expect("a clone");
            std::thread::spawn(move || {
                let mut buf = [0u8; 1024];
                while reader.read(&mut buf).map(|n| n > 0).unwrap_or(false) {}
            });
            streams.push(stream);
        }
        streams
    });
    let mut s = Session::new();
    s.set_load_timeout(Duration::from_secs(3));
    let url = format!("http://{addr}/never-answers");
    let started = Instant::now();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        s.open_url(&url, View::desktop());
    }));
    let took = started.elapsed();
    let message = match outcome {
        Ok(()) => panic!("a load that never answers must panic"),
        Err(payload) => payload
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| payload.downcast_ref::<&str>().map(|m| (*m).to_string()))
            .unwrap_or_default(),
    };
    assert!(
        took < Duration::from_secs(20),
        "it gave up after {took:?}, not at once or never"
    );
    assert!(
        message.contains(&url),
        "the panic names the address: {message}"
    );
    assert!(
        message.contains("page load 1"),
        "the panic names the load count: {message}"
    );
    assert_eq!(s.loads(), 1);
    drop(s);
    // Unblock the helper thread: a connection to the port ends its accept loop's wait.
    for _ in 0..6 {
        let _ = std::net::TcpStream::connect(addr);
    }
    let _ = held.join();
}

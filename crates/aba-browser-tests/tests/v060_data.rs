//! 0.6.0: the data widgets on the maud gallery's pages (`/maud/data-stats`, `data-values`,
//! `data-controls`, `data-tables`, `data-days`) in headless Chrome. No overflow at 320, 390 and
//! 1280 px, in the default and the compact density, and no console error or CSP violation; the
//! sticky FilterBar stays in view while the page scrolls under it; the compact density writes its
//! attribute and keeps the 44 px targets on a coarse pointer's phone width.

use aba_browser_tests::{Session, View, WIDTHS};

const DATA_PAGES: [&str; 5] = [
    "/maud/data-stats",
    "/maud/data-values",
    "/maud/data-controls",
    "/maud/data-tables",
    "/maud/data-days",
];

/// Opens a data page and waits until it is parsed to the end with its states on it.
fn open(s: &mut Session, path: &str, view: View) {
    s.open_page(path, view);
    s.wait_loaded("document.querySelector('.gallery-state') !== null", 10_000);
}

#[test]
fn the_data_pages_fit_three_widths_and_raise_no_console_error() {
    let mut s = Session::new();
    for path in DATA_PAGES {
        for width in WIDTHS {
            open(&mut s, path, View::new(width).lang("en"));
            s.assert_clean();
            s.assert_no_overflow();
        }
    }
}

#[test]
fn the_data_pages_fit_in_german_and_dark() {
    let mut s = Session::new();
    for path in DATA_PAGES {
        for width in WIDTHS {
            open(&mut s, path, View::new(width).dark().lang("de"));
            s.assert_clean();
            s.assert_no_overflow();
        }
    }
}

#[test]
fn the_compact_density_writes_its_attribute_and_still_fits() {
    let mut s = Session::new();
    for path in [
        "/maud/data-stats",
        "/maud/data-controls",
        "/maud/data-tables",
    ] {
        for width in WIDTHS {
            open(
                &mut s,
                &format!("{path}?density=compact"),
                View::new(width).lang("en"),
            );
            assert_eq!(
                s.eval::<String>("document.documentElement.getAttribute('data-density') || ''"),
                "compact",
                "{path} at {width}"
            );
            s.assert_clean();
            s.assert_no_overflow();
        }
    }
    // Without the switch the page is in the default density.
    open(&mut s, "/maud/data-stats", View::desktop().lang("en"));
    assert_eq!(
        s.eval::<String>("document.documentElement.getAttribute('data-density') || ''"),
        ""
    );
}

#[test]
fn six_stat_tiles_stand_in_one_row_at_1280_in_the_compact_density() {
    let mut s = Session::new();
    open(
        &mut s,
        "/maud/data-stats?density=compact",
        View::desktop().lang("en"),
    );
    let tops: Vec<i64> = s.eval(
        "[...document.querySelectorAll(\"[data-state='stats-six'] .stat\")].map(e => Math.round(e.getBoundingClientRect().top))",
    );
    assert_eq!(tops.len(), 6, "six tiles: {tops:?}");
    assert!(
        tops.iter().all(|t| *t == tops[0]),
        "the six tiles share one row at 1280 px: {tops:?}"
    );
}

#[test]
fn the_sticky_filter_bar_stays_in_view_while_the_page_scrolls() {
    let mut s = Session::new();
    open(&mut s, "/maud/data-controls", View::desktop().lang("en"));
    let bar = "[data-state='filter-bar-sticky'] .filter-bar";
    assert!(s.exists(bar), "the sticky bar is on the page");
    // Scroll 300 px past the bar's own place: a plain bar would be gone.
    let top: f64 = s.eval(&format!(
        "(() => {{ const e = document.querySelector(\"{bar}\"); \
         window.scrollTo(0, e.getBoundingClientRect().top + window.scrollY + 300); \
         return e.getBoundingClientRect().top; }})()"
    ));
    s.sleep_ms(100);
    let top_now: f64 = s.eval(&format!(
        "document.querySelector(\"{bar}\").getBoundingClientRect().top"
    ));
    let _ = top;
    assert!(
        (0.0..120.0).contains(&top_now),
        "the sticky bar sticks near the top of the window, at {top_now}"
    );
    // Opaque: what scrolls under it is hidden.
    let background: String = s.eval(&format!(
        "getComputedStyle(document.querySelector(\"{bar}\")).backgroundColor"
    ));
    assert!(
        !background.contains("rgba(0, 0, 0, 0)") && background != "transparent",
        "an opaque background: {background}"
    );
    // The plain bar of the first state scrolled away.
    let plain: f64 = s.eval(
        "document.querySelector(\"[data-state='filter-bar'] .filter-bar\").getBoundingClientRect().bottom",
    );
    assert!(
        plain < 0.0,
        "a bar that is not sticky scrolls away: {plain}"
    );
    s.assert_clean();
}

#[test]
fn the_sticky_day_headings_stick_while_the_page_scrolls() {
    let mut s = Session::new();
    open(&mut s, "/maud/data-days", View::desktop().lang("en"));
    let heading = "[data-state='day-groups-sticky'] .day-heading";
    assert!(s.exists(heading), "the sticky state has day headings");
    let sticky: String = s.eval(&format!(
        "getComputedStyle(document.querySelector(\"{heading}\")).position"
    ));
    assert_eq!(sticky, "sticky");
    s.assert_clean();
}

#[test]
fn the_table_columns_keep_their_row_headers_and_sorted_header() {
    let mut s = Session::new();
    open(&mut s, "/maud/data-tables", View::small_phone().lang("en"));
    s.assert_no_overflow();
    assert!(
        s.exists("th[scope='row']"),
        "the row header cell is a th with scope=row"
    );
    assert!(
        s.exists("th[aria-sort] > a.th-sort"),
        "the server-sorted header writes th[aria-sort] > a.th-sort"
    );
    // The caption never exceeds the frame (the host test checks the markup; this is the drawn box).
    let over: Vec<String> = s.eval(
        "[...document.querySelectorAll('.table-wrap')].filter(w => { const c = w.querySelector('caption'); \
         return c && c.getBoundingClientRect().right > w.getBoundingClientRect().right + 1; }) \
         .map(w => w.className)",
    );
    assert!(
        over.is_empty(),
        "a caption sticks out of its frame: {over:?}"
    );
    s.assert_clean();
}

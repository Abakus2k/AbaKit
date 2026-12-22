//! 0.10.0: the live displays, in headless Chrome under the production CSP. The Leptos pages are
//! `/data/readout` and the others of `pages/live.rs`, the maud twins stand on `/maud/live`.

use aba_browser_tests::{Session, View, js_string};

const EN: View = View::phone().lang("en");
const PALETTES: [&str; 5] = ["aba", "ember", "ocean", "plum", "contrast"];

/// The Leptos pages of this file.
const PAGES: [&str; 4] = [
    "/data/readout",
    "/data/gauge",
    "/data/status-lights",
    "/data/timeline",
];

fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

// ---- the pages are clean ----------------------------------------------------------------------

#[test]
fn the_live_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    for page in PAGES {
        s.check_page(page);
    }
    for view in View::all() {
        s.open_page("/maud/live", view);
        s.assert_clean();
        s.assert_no_overflow();
        s.screenshot(&format!("maud-live-{}", view.slug()));
    }
}

#[test]
fn the_live_pages_are_clean_in_every_palette() {
    for page in PAGES {
        // One browser per page: a tab stays under 50 loads.
        let mut s = Session::new();
        for palette in PALETTES {
            for view in [
                View::small_phone().palette(palette).light(),
                View::small_phone().palette(palette).dark(),
            ] {
                s.open(page, view);
                s.assert_no_overflow();
                s.screenshot(&format!("{}-{}", page.replace('/', "-"), view.slug()));
                s.assert_clean();
            }
        }
    }
}

/// The two twins draw the same (an arc is as high as its column is wide, so it is left out): the size of every piece of a state's blocks.
fn sizes(s: &Session, state: &str, block: &str) -> Vec<Vec<f64>> {
    s.eval(&format!(
        "[...document.querySelectorAll({})].map(b => [...b.children]).flat()\
         .map(e => e.getBoundingClientRect()).map(r => [Math.round(r.width), Math.round(r.height)])",
        js_string(&at(state, block))
    ))
}

#[test]
fn the_twins_draw_the_same_blocks() {
    let mut s = Session::new();
    let blocks = [
        ("/data/readout", "readout-states", ".readout"),
        ("/data/gauge", "gauge-bars", ".gauge"),
        ("/data/timeline", "timeline", ".timeline-step"),
    ];
    for (page, state, block) in blocks {
        s.open(page, View::desktop().lang("en"));
        let leptos: Vec<f64> = sizes(&s, state, block).iter().map(|b| b[1]).collect();
        s.open_page("/maud/live", View::desktop().lang("en"));
        let maud: Vec<f64> = sizes(&s, state, block).iter().map(|b| b[1]).collect();
        assert!(!leptos.is_empty(), "{state}");
        assert_eq!(leptos, maud, "{state}");
    }
}

// ---- readout ----------------------------------------------------------------------------------

/// Watches a page for `ms`: the boxes `boxes` lists at every frame, as the count of distinct
/// layouts, and how often the live regions changed.
fn watch(s: &Session, boxes: &str, ms: u64) -> (usize, u32) {
    let _: bool = s.eval(&format!(
        "(() => {{ const w = window.__watch = {{ seen: new Set(), said: 0, on: true }}; \
         const read = () => {{ if (!w.on) return; \
           w.seen.add(JSON.stringify([...document.querySelectorAll({})].map(e => {{ \
             const r = e.getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map(n => Math.round(n * 10)); }}))); \
           requestAnimationFrame(read); }}; \
         document.querySelectorAll('[role=status], [aria-live]').forEach(n => \
           new MutationObserver(m => {{ w.said += m.length; }}).observe(n, {{ childList: true, characterData: true, subtree: true }})); \
         read(); return true; }})()",
        js_string(boxes)
    ));
    s.sleep_ms(ms);
    s.eval("(() => { const w = window.__watch; w.on = false; return [w.seen.size, w.said]; })()")
}

#[test]
fn ten_values_a_second_move_nothing_and_say_nothing() {
    let mut s = Session::new();
    for view in [EN, View::small_phone().lang("en"), View::desktop()] {
        s.open("/data/readout", view);
        // The readout that keeps the longest text it has shown has seen it all by now.
        s.wait_until(
            "+document.querySelector('[data-ticks]').dataset.ticks > 32",
            9000,
        );
        let before: u32 = s.eval("+document.querySelector('[data-ticks]').dataset.ticks");
        let everything = format!(
            "{}, {}, {}, {}",
            at("readout-live", ".readout"),
            at("readout-live", ".live-number"),
            at("readout-live", ".live-unit"),
            at("readout-live", ".live-trend")
        );
        let (layouts, said) = watch(&s, &everything, 3300);
        let after: u32 = s.eval("+document.querySelector('[data-ticks]').dataset.ticks");
        assert!(after > before + 15, "the feed ran: {before} to {after}");
        assert_eq!(layouts, 1, "the layout moved at {}", view.width);
        assert_eq!(said, 0, "a value was announced");
        s.assert_clean();
    }
}

#[test]
fn a_state_change_moves_nothing_and_is_said_once_when_it_lasts() {
    let mut s = Session::new();
    s.open("/data/readout", EN);
    let region = at("readout-live", "[role=status]");
    let block = at("readout-live", ".readout");
    let height = |s: &Session| -> f64 {
        s.eval(&format!(
            "document.querySelector({}).getBoundingClientRect().height",
            js_string(&block)
        ))
    };
    let normal = height(&s);
    assert_eq!(s.text(&region), "");
    // A state that does not last is not said.
    s.click("#to-warning");
    assert!(
        s.attr(&block, "class")
            .unwrap_or_default()
            .contains("warning")
    );
    s.click("#to-normal");
    s.sleep_ms(1300);
    assert_eq!(s.text(&region), "");
    // One that lasts is, once, after a second.
    s.click("#to-caution");
    assert_eq!(s.text(&at("readout-live", ".live-state")), "Caution");
    assert!(
        (height(&s) - normal).abs() < 0.1,
        "the state moved the readout"
    );
    assert_eq!(s.text(&region), "");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent === 'Altitude: Caution'",
            js_string(&region)
        ),
        3000,
    );
    // And so is the way back to normal.
    s.click("#to-normal");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent === 'Altitude: Normal'",
            js_string(&region)
        ),
        3000,
    );
    s.assert_clean();
}

#[test]
fn a_readout_reads_as_a_group_with_its_value_and_its_state() {
    let mut s = Session::new();
    s.open("/data/readout", EN);
    let group = s.ax_of(&at("readout-states", ".readout.caution"));
    assert_eq!(
        (group.role.as_str(), group.name.as_str()),
        ("group", "Temperature")
    );
    // The text that only keeps the width is not read.
    let names: Vec<String> = s.ax_tree().into_iter().map(|n| n.name).collect();
    assert_eq!(
        names
            .iter()
            .filter(|n| *n == "71.3" || *n == "71.2")
            .count()
            % 2,
        0
    );
    assert!(names.iter().any(|n| n == "Caution"));
    assert!(names.iter().any(|n| n == "rising"));
    // Forced colours: the strongest state keeps an edge of its own.
    s.forced_colors(true);
    let style: String = s.eval(&format!(
        "getComputedStyle(document.querySelector({})).borderTopStyle",
        js_string(&at("readout-states", ".readout.warning"))
    ));
    assert_eq!(style, "double");
    s.forced_colors(false);
}

// ---- gauge ------------------------------------------------------------------------------------

#[test]
fn the_marker_stands_where_the_value_is_and_nothing_else_moves() {
    let mut s = Session::new();
    s.open("/data/gauge", EN);
    // The marker of the bar at 40 of 80 is over the middle of the track, the one beyond the range
    // over its end, and it stays inside the card.
    let at = |s: &Session, n: usize| -> Vec<f64> {
        s.eval(&format!(
            "(() => {{ const g = document.querySelectorAll({})[{n}]; \
             const t = g.querySelector('.gauge-track').getBoundingClientRect(); \
             const m = g.querySelector('.gauge-needle').getBoundingClientRect(); \
             const c = g.getBoundingClientRect(); \
             return [((m.left + m.right) / 2 - t.left) / t.width, c.right - m.right]; }})()",
            js_string(&at("gauge-bars", ".gauge"))
        ))
    };
    assert!((at(&s, 0)[0] - 0.5).abs() < 0.01, "{:?}", at(&s, 0));
    let beyond = at(&s, 2);
    assert!(
        (beyond[0] - 1.0).abs() < 0.01 && beyond[1] >= 2.0,
        "{beyond:?}"
    );
    // The live ones: only the marker moves.
    let still = format!(
        "{}, {}, {}, {}",
        self::at("gauge-live", ".gauge"),
        self::at("gauge-live", ".live-number"),
        self::at("gauge-live", ".live-unit"),
        self::at("gauge-live", ".gauge-zone")
    );
    let marker = format!(
        "document.querySelector({}).getBoundingClientRect().left",
        js_string(&self::at("gauge-live", ".gauge-needle"))
    );
    let before: f64 = s.eval(&marker);
    let (layouts, said) = watch(&s, &still, 2500);
    let after: f64 = s.eval(&marker);
    assert_eq!((layouts, said), (1, 0));
    assert!((after - before).abs() > 1.0, "the marker stood still");
    s.assert_clean();
}

#[test]
fn a_gauge_reads_as_a_meter_with_its_value() {
    let mut s = Session::new();
    s.open("/data/gauge", EN);
    let dial = self::at("gauge-bars", ".gauge.caution .gauge-dial");
    let meter = s.ax_of(&dial);
    assert_eq!(
        (meter.role.as_str(), meter.name.as_str()),
        ("meter", "In a caution zone")
    );
    assert_eq!(
        s.attr(&dial, "aria-valuetext").as_deref(),
        Some("58.0 bar, Caution")
    );
    // Without a value it is a picture, not a meter without a value.
    let none = s.ax_of(&self::at("gauge-bars", ".gauge.no-data .gauge-dial"));
    assert_eq!(none.role, "image");
    // The zones differ in thickness, not only in colour.
    let heights: Vec<f64> = s.eval(&format!(
        "[...document.querySelector({}).querySelectorAll('.gauge-zone')].map(z => z.getBoundingClientRect().height)",
        js_string(&self::at("gauge-bars", ".gauge"))
    ));
    assert_eq!(heights, [8.0, 12.0, 12.0, 16.0, 16.0]);
}

// ---- status lights ----------------------------------------------------------------------------

#[test]
fn a_panel_says_the_changes_of_a_second_together_and_a_lamp_counts_its_time() {
    let mut s = Session::new();
    s.open("/data/status-lights", EN);
    let region = at("lamps-live", "[role=status]");
    let pump = at("lamps-live", ".lamp");
    let says = |s: &Session, text: &str| {
        s.wait_until(
            &format!(
                "document.querySelector({}).textContent.trim() === {}",
                js_string(&region),
                js_string(text)
            ),
            4000,
        );
    };
    assert_eq!(s.text(&region), "");
    assert!(!s.exists(&at("lamps-live", ".lamp-age")), "no change yet");
    // Two changes at once are one sentence.
    s.click("#pump-warning");
    s.click("#heater-caution");
    assert!(
        s.attr(&pump, "class")
            .unwrap_or_default()
            .contains("warning")
    );
    says(&s, "Pump: Warning. Heater: Caution");
    // The time since the change counts on.
    s.wait_until(
        &format!(
            "/^for [2-9] s$/.test(document.querySelector({}).textContent)",
            js_string(&at("lamps-live", ".lamp-age"))
        ),
        5000,
    );
    // Back within the second: nothing is said, and the last sentence goes in the end.
    s.click("#pump-ok");
    s.click("#pump-warning");
    s.sleep_ms(1300);
    assert_eq!(s.text(&region), "Pump: Warning. Heater: Caution");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.trim() === ''",
            js_string(&region)
        ),
        9000,
    );
    // The same change later is said again.
    s.click("#pump-ok");
    says(&s, "Pump: OK");
    let panel = s.ax_of(&at("lamps-live", ".lamps"));
    assert_eq!(
        (panel.role.as_str(), panel.name.as_str()),
        ("group", "Changing systems")
    );
    s.assert_clean();
}

// ---- timeline ---------------------------------------------------------------------------------

/// How the marks of a timeline stand: the distinct left edges and the distinct tops.
fn marks(s: &Session, state: &str) -> (usize, usize) {
    let edges = |edge: &str| {
        s.eval::<usize>(&format!(
            "new Set([...document.querySelectorAll({})].map(e => \
             Math.round(e.getBoundingClientRect().{edge}))).size",
            js_string(&at(state, ".timeline-mark"))
        ))
    };
    (edges("left"), edges("top"))
}

#[test]
fn a_timeline_is_upright_in_a_narrow_place_and_along_the_line_in_a_wide_one() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::phone()] {
        s.open("/data/timeline", view.lang("en"));
        assert_eq!(marks(&s, "timeline"), (1, 5), "upright on a phone");
    }
    s.open("/data/timeline", View::desktop().lang("en"));
    assert_eq!(marks(&s, "timeline"), (5, 1), "along the line");
    assert_eq!(marks(&s, "timeline-narrow"), (1, 5), "its own place counts");
    let (_, rows) = marks(&s, "timeline-long");
    assert!(rows >= 2, "nine steps wrap");
    s.assert_clean();
}

#[test]
fn a_running_timeline_changes_only_with_a_step_and_says_it_once() {
    let mut s = Session::new();
    s.open("/data/timeline", EN);
    let list = at("timeline-live", ".timeline-steps");
    let region = at("timeline-live", "[role=status]");
    let step = at("timeline-live", "[aria-current=step]");
    let boxes = at("timeline-live", ".timeline-step");
    let ax = s.ax_of(&list);
    assert_eq!((ax.role.as_str(), ax.name.as_str()), ("list", "Running"));
    // Ten values of `now` a second, and nothing moves or speaks.
    let (layouts, said) = watch(&s, &boxes, 1200);
    assert_eq!((layouts, said), (1, 0), "a quiet clock");
    assert!(s.text(&step).contains("Current"));
    s.click("#run-clock");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.trim() === 'Full power: Overdue'",
            js_string(&region)
        ),
        6000,
    );
    assert!(s.text(&step).contains("Overdue"));
    s.click("#full-power");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.trim() === 'Cut-off: Current'",
            js_string(&region)
        ),
        4000,
    );
    assert!(s.text(&step).contains("Cut-off"));
    s.assert_clean();
}

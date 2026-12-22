//! 0.10.0: the live displays, in headless Chrome under the production CSP. The Leptos pages are
//! `/data/readout` and the others of `pages/live.rs`, the maud twins stand on `/maud/live`.

use aba_browser_tests::{Session, View, js_string};

const EN: View = View::phone().lang("en");
const PALETTES: [&str; 5] = ["aba", "ember", "ocean", "plum", "contrast"];

/// The Leptos pages of this file.
const PAGES: [&str; 1] = ["/data/readout"];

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

/// The two twins draw the same: the size of every piece of a state's blocks.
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
    let blocks = [("/data/readout", "readout-states", ".readout")];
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

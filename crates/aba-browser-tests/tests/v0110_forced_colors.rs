//! The drawings of 0.10.0 and 0.11.0 in forced colours (Windows high contrast), in headless Chrome
//! under the production CSP, with the system's light and dark palettes: the live chart's lines and
//! series, the ground track's line, markers and areas, the lamps, the timeline's states, the
//! gauge's zones, the held button's bar and the rehearsal look. Each is painted in a colour that
//! is not the ground's, and a state is told by something that is not a colour: a dash, a
//! thickness, a shape, a word.

use aba_browser_tests::{Session, View, js_string};
use chromiumoxide::cdp::browser_protocol::input::{
    DispatchMouseEventParams, DispatchMouseEventType, MouseButton,
};

/// The system's light and dark palettes: the ground is white in one and black in the other, so a
/// colour that stays as written shows up in one of them.
const VIEWS: [View; 2] = [View::phone().lang("en"), View::phone().lang("en").dark()];

/// Opens `page` in `view` with forced colours on.
fn open(s: &mut Session, page: &str, view: View) {
    s.open(page, view);
    s.forced_colors(true);
    assert!(
        s.eval::<bool>("matchMedia('(forced-colors: active)').matches"),
        "forced colours are not on"
    );
}

fn at(state: &str, rest: &str) -> String {
    format!("[data-state='{state}'] {rest}")
}

/// `script` (a function of the element `e`) for every element at `selector`; at least one.
fn each<T: serde::de::DeserializeOwned>(s: &Session, selector: &str, script: &str) -> Vec<T> {
    let found: Vec<T> = s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => {script})",
        js_string(selector)
    ));
    assert!(!found.is_empty(), "nothing at {selector}");
    found
}

/// Every element at `selector` paints its `part` (`stroke`, `fill`, `border` for its top edge or
/// `foot` for its bottom edge) in a colour that is there and is not the ground's, and is not
/// hidden or see-through.
fn assert_inked(s: &Session, selector: &str, part: &str) {
    let script = format!(
        "(() => {{ const p = document.createElement('p'); p.style.color = 'Canvas'; \
         document.body.append(p); const ground = getComputedStyle(p).color; p.remove(); \
         const c = getComputedStyle(e); \
         const colour = {{ stroke: c.stroke, fill: c.fill, border: c.borderTopColor, \
           foot: c.borderBottomColor }}[{part}]; \
         const width = {{ stroke: parseFloat(c.strokeWidth), fill: 1, \
           border: c.borderTopStyle === 'none' ? 0 : parseFloat(c.borderTopWidth), \
           foot: c.borderBottomStyle === 'none' ? 0 : parseFloat(c.borderBottomWidth) }}[{part}]; \
         const clear = ['none', 'transparent', 'rgba(0, 0, 0, 0)'].includes(colour); \
         return !clear && colour !== ground && width > 0 && c.visibility === 'visible' \
           && parseFloat(c.opacity) > 0.3 ? '' : {part} + ' ' + colour + ' ' + width; }})()",
        part = js_string(part),
    );
    let faults: Vec<String> = each(s, selector, &script);
    let faults: Vec<&String> = faults.iter().filter(|f| !f.is_empty()).collect();
    assert!(faults.is_empty(), "{selector} on the ground: {faults:?}");
}

/// The entries of `told` are all different.
fn assert_apart(what: &str, told: &[String]) {
    let mut unlike = told.to_vec();
    unlike.sort();
    unlike.dedup();
    assert_eq!(unlike.len(), told.len(), "{what}: {told:?}");
}

/// The stroke as a shape tells it: its dash and its width.
const STROKE: &str = "(c => c.strokeDasharray + ' ' + c.strokeWidth)(getComputedStyle(e))";

#[test]
fn the_live_chart_keeps_its_lines_and_its_series_apart() {
    let mut s = Session::new();
    for view in VIEWS {
        open(&mut s, "/data/live-chart", view);
        let chart = |rest: &str| at("live-chart-gaps", rest);
        assert_inked(&s, &chart(".chart-series .chart-path"), "stroke");
        assert_inked(&s, &chart(".chart-limit"), "stroke");
        assert_inked(&s, &chart(".chart-mark"), "stroke");
        let lines: Vec<String> = each(&s, &chart(".chart-series .chart-path"), STROKE);
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert_apart("the three series", &lines);
        // The legend draws the same dashes beside the names.
        assert_inked(&s, &chart(".chart-legend .chart-swatch line"), "stroke");
        let keys: Vec<String> = each(&s, &chart(".chart-legend .chart-swatch line"), STROKE);
        assert_apart("the three keys", &keys);
        s.screenshot(&format!("forced-live-chart-{}", view.scheme));
    }
    s.assert_clean();
}

#[test]
fn the_ground_track_keeps_its_line_its_markers_and_its_areas() {
    let mut s = Session::new();
    for view in VIEWS {
        open(&mut s, "/data/ground-track", view);
        let track = |rest: &str| at("ground-track", rest);
        assert_inked(&s, &track(".track-path"), "stroke");
        assert_inked(&s, &track(".track-doubt"), "stroke");
        assert_inked(&s, &track(".track-head"), "fill");
        assert_inked(&s, &track(".track-marker"), "fill");
        // Each kind of marker has a shape of its own.
        let shapes: Vec<String> = each(
            &s,
            &track(".track-plot .track-marker"),
            "e.tagName + ' ' + (e.getAttribute('d') || '').replace(/[-0-9.]+/g, '#')",
        );
        assert_apart("the markers", &shapes);
        s.screenshot(&format!("forced-track-{}", view.scheme));

        open(&mut s, "/data/ground-track-areas", view);
        let areas = at("track-areas", ".track-plot > svg > .track-area");
        assert_inked(&s, &areas, "stroke");
        // Each kind of area (its class: the stroke, and old news) has a stroke of its own.
        let drawn: Vec<(String, String)> = each(
            &s,
            &areas,
            "(c => [e.getAttribute('class'), c.strokeDasharray + ' ' + c.strokeWidth + ' ' + \
             c.opacity])(getComputedStyle(e))",
        );
        let kinds: std::collections::BTreeMap<String, String> = drawn.into_iter().collect();
        assert_eq!(kinds.len(), 4, "{kinds:?}");
        assert_apart("the areas", &kinds.into_values().collect::<Vec<_>>());
        s.screenshot(&format!("forced-track-areas-{}", view.scheme));
    }
    s.assert_clean();
}

#[test]
fn the_lamps_keep_their_edges_and_say_their_state_without_colour() {
    let mut s = Session::new();
    for view in VIEWS {
        open(&mut s, "/data/status-lights", view);
        let lamps = |rest: &str| at("lamps", rest);
        assert_inked(&s, &lamps(".lamp"), "border");
        assert_inked(&s, &lamps(".lamp-light"), "border");
        // Off, ok, caution, warning, unknown: the first five lamps of the panel.
        let told: Vec<String> = each(
            &s,
            &lamps(".lamp:nth-child(-n+5)"),
            "e.querySelector('.lamp-state').textContent + '|' + \
             e.querySelector('.lamp-light').innerHTML.replace(/<!--.*?-->/g, '')",
        );
        assert_eq!(told.len(), 5);
        let words: Vec<String> = told
            .iter()
            .map(|t| t.split('|').next().unwrap_or("").to_string())
            .collect();
        let drawings: Vec<String> = told
            .iter()
            .map(|t| t.split_once('|').map_or("", |p| p.1).to_string())
            .collect();
        assert_apart("the lamps' words", &words);
        assert_apart("the lamps' drawings", &drawings);
        // A warning has a double edge, an unknown state a dashed one.
        let edges: Vec<String> = each(
            &s,
            &lamps(".lamp.warning, [data-state='lamps'] .lamp.unknown"),
            "getComputedStyle(e).borderTopStyle",
        );
        assert_eq!(edges, ["double", "dashed"]);
        s.screenshot(&format!("forced-lamps-{}", view.scheme));
    }
    s.assert_clean();
}

#[test]
fn the_timeline_keeps_its_marks_and_says_each_state_without_colour() {
    let mut s = Session::new();
    for view in VIEWS {
        for (page, state) in [
            ("/data/timeline", "timeline"),
            ("/data/timeline-problem", "timeline-problem"),
        ] {
            open(&mut s, page, view);
            let marks = at(state, ".timeline-mark");
            assert_inked(&s, &marks, "border");
            assert_inked(&s, &at(state, ".timeline-mark svg"), "stroke");
            // One entry per state that is on the page: the state's class with what shows it
            // besides the colour.
            let shown: Vec<(String, String)> = each(
                &s,
                &at(state, ".timeline-step"),
                "(c => [e.className, [e.querySelector('.timeline-state').textContent, \
                 e.querySelector('.timeline-mark').innerHTML.replace(/<!--.*?-->/g, ''), \
                 c.borderTopLeftRadius, c.borderTopStyle, c.borderTopWidth].join('|')])\
                 (getComputedStyle(e.querySelector('.timeline-mark')))",
            );
            let mut states = std::collections::BTreeMap::new();
            for (class, look) in shown {
                states.entry(class).or_insert(look);
            }
            assert!(states.len() > 1, "{state}: {states:?}");
            let looks: Vec<String> = states.into_values().collect();
            assert_apart(state, &looks);
            s.screenshot(&format!("forced-{state}-{}", view.scheme));
        }
    }
    s.assert_clean();
}

#[test]
fn the_gauges_keep_their_zones_and_tell_them_by_thickness() {
    let mut s = Session::new();
    for view in VIEWS {
        open(&mut s, "/data/gauge", view);
        for (state, part, size) in [
            ("gauge-bars", "fill", "e.getAttribute('height')"),
            ("gauge-arcs", "stroke", "getComputedStyle(e).strokeWidth"),
        ] {
            let zones = at(state, ".gauge-zone");
            assert_inked(&s, &zones, part);
            assert_inked(&s, &at(state, ".gauge-track"), part);
            assert_inked(&s, &at(state, ".gauge-needle"), "fill");
            let levels: Vec<String> = each(
                &s,
                &at(state, ".gauge:first-child .gauge-zone"),
                &format!("e.getAttribute('class') + ' ' + {size}"),
            );
            let mut sizes: Vec<&str> = levels.iter().filter_map(|l| l.rsplit(' ').next()).collect();
            sizes.sort_unstable();
            sizes.dedup();
            assert_eq!(sizes.len(), 3, "{state}: {levels:?}");
            // A gauge in a caution or warning zone says so in words and with its edge.
            let told: Vec<String> = each(
                &s,
                &at(state, ".gauge:nth-child(-n+3)"),
                "(c => e.querySelector('.live-state').textContent + '|' + c.borderTopStyle + \
                 '|' + c.borderTopWidth)(getComputedStyle(e))",
            );
            assert_apart(state, &told);
        }
        s.screenshot(&format!("forced-gauge-{}", view.scheme));
    }
    s.assert_clean();
}

fn mouse(s: &Session, kind: DispatchMouseEventType, (x, y): (f64, f64), buttons: i64) {
    let event = DispatchMouseEventParams::builder()
        .r#type(kind)
        .x(x)
        .y(y)
        .buttons(buttons)
        .button(MouseButton::Left)
        .click_count(1)
        .build()
        .expect("a mouse event");
    s.block_on(s.page().execute(event)).expect("the mouse");
}

#[test]
fn the_held_button_shows_its_bar_and_changes_its_words_while_it_is_held() {
    let mut s = Session::new();
    for view in VIEWS {
        open(&mut s, "/data/hold", view);
        // The bar grows along the lower edge while the button is held.
        let bar = "#ev .hold-bar";
        let scale = format!(
            "new DOMMatrix(getComputedStyle(document.querySelector({})).transform).a",
            js_string(bar)
        );
        assert_eq!(s.eval::<f64>(&scale), 0.0);
        let middle = s.middle("#ev");
        mouse(&s, DispatchMouseEventType::MousePressed, middle, 1);
        s.wait_until(&format!("{scale} > 0.2"), 3_000);
        assert_inked(&s, bar, "foot");
        s.screenshot(&format!("forced-hold-{}", view.scheme));
        mouse(&s, DispatchMouseEventType::MouseReleased, middle, 0);
        s.wait_until(&format!("{scale} === 0"), 3_000);
        // A button with words for the hold shows those in place of its label.
        let button = "#practice-area .hold-btn";
        let words = format!("{button} .hold-label, {button} .hold-keep");
        let shown =
            |s: &Session| -> Vec<String> { each(s, &words, "getComputedStyle(e).visibility") };
        assert_eq!(shown(&s), ["visible", "hidden"]);
        let middle = s.middle(button);
        mouse(&s, DispatchMouseEventType::MousePressed, middle, 1);
        s.wait_until(
            &format!(
                "getComputedStyle(document.querySelector({})).visibility === 'visible'",
                js_string(&format!("{button} .hold-keep"))
            ),
            3_000,
        );
        assert_eq!(shown(&s), ["hidden", "visible"]);
        mouse(&s, DispatchMouseEventType::MouseReleased, middle, 0);
    }
    s.assert_clean();
}

#[test]
fn a_rehearsal_stays_dashed_and_patterned() {
    let mut s = Session::new();
    for view in VIEWS {
        open(&mut s, "/data/hold", view);
        for practice in ["#as-practice", "#practice-area"] {
            assert_inked(&s, practice, "border");
            let look: Vec<String> = each(
                &s,
                practice,
                "(c => c.borderTopStyle + ' ' + (c.backgroundImage.includes('repeating') ? \
                 'striped' : c.backgroundImage))(getComputedStyle(e))",
            );
            assert_eq!(look, ["dashed striped"], "{practice}");
        }
        assert_inked(&s, "#as-danger", "border");
        let other: Vec<String> = each(&s, "#as-danger", "getComputedStyle(e).borderTopStyle");
        assert_eq!(other, ["solid"]);
        s.screenshot(&format!("forced-practice-{}", view.scheme));
    }
    s.assert_clean();
}

//! 0.12.0 in headless Chrome under the production CSP: tables with widths whose columns and rows
//! stand still under a live feed, cells on one line, and lights for an answer that go through
//! yes, no and not known without moving anything. The Leptos pages are `pages/v0120_fixed.rs` of
//! the gallery, the maud twins stand on `/maud/fixed-answers`.

use aba_browser_tests::{Session, View, js_string};

const TABLES: &str = "/data/fixed-columns";
const LIGHTS: &str = "/data/answer-lights";
const MAUD: &str = "/maud/fixed-answers";

const PHONE: View = View::small_phone().lang("en");
const DESK: View = View::desktop().lang("en");

fn at(state: &str, rest: &str) -> String {
    format!("[data-state='{state}'] {rest}")
}

/// Every selector of `parts` inside the state.
fn all_of(state: &str, parts: &[&str]) -> String {
    parts
        .iter()
        .map(|part| at(state, part))
        .collect::<Vec<_>>()
        .join(", ")
}

fn run(s: &Session, script: &str) {
    let _: bool = s.eval(&format!("(() => {{ {script}; return true; }})()"));
}

/// A press by script: it moves no focus and no pointer.
fn press(s: &Session, selector: &str) {
    run(
        s,
        &format!("document.querySelector({}).click()", js_string(selector)),
    );
}

/// Starts to record the boxes at `selector` at every frame. A box in a table counts from the
/// table's corner, so a frame that is scrolled sideways moves nothing; every other one from the
/// page's.
fn watch(s: &Session, selector: &str) {
    run(
        s,
        &format!(
            "const w = window.__watch = {{ seen: new Set(), on: true }}; \
             const read = () => {{ if (!w.on) return; \
               w.seen.add(JSON.stringify([...document.querySelectorAll({})].map(e => {{ \
                 const r = e.getBoundingClientRect(); const t = e.closest('table'); \
                 const from = t && t !== e ? t.getBoundingClientRect() : {{ left: -scrollX, top: -scrollY }}; \
                 return [r.left - from.left, r.top - from.top, r.width, r.height].map(n => Math.round(n * 10)); }}))); \
               requestAnimationFrame(read); }}; \
             read()",
            js_string(selector)
        ),
    );
}

/// How many different layouts the watch saw.
fn layouts(s: &Session) -> usize {
    s.eval("(() => { window.__watch.on = false; return window.__watch.seen.size; })()")
}

fn compact(s: &Session, on: bool) {
    if on {
        run(s, "document.documentElement.dataset.density = 'compact'");
    }
}

fn legible(s: &Session, on: bool) {
    if on {
        run(s, "document.documentElement.classList.add('legible')");
    }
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

/// The width of the element's text and the width its box has for it.
const TEXT_AND_ROOM: &str = "(() => { const r = document.createRange(); r.selectNodeContents(e); \
    const c = getComputedStyle(e); \
    return [r.getBoundingClientRect().width, \
      e.getBoundingClientRect().width - parseFloat(c.paddingLeft) - parseFloat(c.paddingRight)]; })()";

fn assert_fits(s: &Session, selector: &str) {
    for [text, room] in each::<[f64; 2]>(s, selector, TEXT_AND_ROOM) {
        assert!(
            text <= room + 0.5,
            "{selector}: a text of {text} px in {room} px"
        );
    }
    for over in each::<bool>(s, selector, "e.scrollWidth > e.clientWidth") {
        assert!(!over, "{selector} is cut");
    }
}

// ---- the pages ---------------------------------------------------------------------------------

#[test]
fn the_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    for page in [TABLES, LIGHTS] {
        s.check_page(page);
    }
    for view in View::all() {
        s.open_page(MAUD, view);
        s.assert_no_overflow();
        s.assert_clean();
        s.screenshot(&format!("maud-fixed-answers-{}", view.slug()));
    }
}

// ---- tables ------------------------------------------------------------------------------------

const TABLE_PARTS: [&str; 6] = [
    "table", "thead th", "tbody tr", "tbody th", "tbody td", ".below",
];

/// Thirty rows twice a second for three seconds, with a sort pressed on the way.
fn feed(s: &Session, state: &str) -> usize {
    press(s, &at(state, ".run"));
    watch(s, &all_of(state, &TABLE_PARTS));
    s.sleep_ms(1400);
    press(s, &at(state, "thead th:nth-child(2) .th-sort"));
    s.sleep_ms(1800);
    let seen = layouts(s);
    let steps: u32 = s.eval(&format!(
        "+document.querySelector({}).dataset.step",
        js_string(&at(state, ".below"))
    ));
    assert!(steps >= 5, "{state}: the feed ran {steps} steps");
    seen
}

#[test]
fn a_live_table_with_widths_moves_no_row_no_column_and_nothing_below() {
    let mut s = Session::new();
    for view in [PHONE, DESK] {
        for dense in [false, true] {
            s.open(TABLES, view);
            compact(&s, dense);
            assert_eq!(
                feed(&s, "fixed-live"),
                1,
                "the table moved at {} (compact: {dense})",
                view.width
            );
            assert_eq!(
                s.attr(&at("fixed-live", "thead th:nth-child(2)"), "aria-sort")
                    .as_deref(),
                Some("ascending"),
                "the sort was pressed"
            );
            s.assert_no_overflow();
            s.assert_clean();
        }
    }
}

/// The control of the test above: the same feed without widths does move.
#[test]
fn the_same_table_without_widths_moves_under_the_feed() {
    let mut s = Session::new();
    s.open(TABLES, PHONE);
    assert!(
        feed(&s, "free-live") > 1,
        "the feed moves nothing: the watch proves nothing"
    );
}

#[test]
fn nine_digits_fit_a_column_of_nine_also_bold() {
    let mut s = Session::new();
    for view in [PHONE, DESK] {
        for dense in [false, true] {
            s.open(TABLES, view);
            compact(&s, dense);
            // The body's cell, the row header and the total in the foot.
            assert_fits(
                &s,
                &at("fixed-nine", "tbody tr:first-child td:nth-child(2)"),
            );
            assert_fits(&s, &at("fixed-nine", "tbody tr:first-child th"));
            assert_fits(&s, &at("fixed-nine", "tfoot td:nth-child(2)"));
            // A text that does not fit is cut with an ellipsis and is whole in the title.
            let note = at("fixed-nine", "tbody tr:first-child td:nth-child(3)");
            assert!(
                each::<bool>(&s, &note, "e.scrollWidth > e.clientWidth")[0],
                "the note is not cut"
            );
            assert_eq!(
                each::<String>(&s, &note, "getComputedStyle(e).textOverflow")[0],
                "ellipsis"
            );
            assert_eq!(
                s.attr(&note, "title").as_deref(),
                Some(
                    "A note that is much longer than the column has room for on any screen, on a phone as on a desk, and so it is cut at the end with an ellipsis while the title keeps every word of it."
                )
            );
        }
    }
}

#[test]
fn nine_bold_digits_stay_on_one_line_also_where_a_cell_may_wrap() {
    let mut s = Session::new();
    for view in [PHONE, DESK] {
        for dense in [false, true] {
            s.open(TABLES, view);
            compact(&s, dense);
            // One line each, though bold digits are wider than the column's own: a wrapped number
            // makes its row higher and moves what is below.
            for part in ["tbody th", "tfoot td:nth-child(2)"] {
                let lines = each::<u32>(
                    &s,
                    &at("fixed-bold", part),
                    "(() => { const r = document.createRange(); r.selectNodeContents(e); return new Set([...r.getClientRects()].filter(x => x.width > 0).map(x => Math.round(x.top))).size; })()",
                )[0];
                assert_eq!(
                    lines, 1,
                    "{part} takes {lines} lines at {} (compact: {dense})",
                    view.width
                );
                assert_fits(&s, &at("fixed-bold", part));
            }
        }
    }
}

#[test]
fn the_free_column_keeps_eight_digits_on_a_phone() {
    let mut s = Session::new();
    for dense in [false, true] {
        s.open(TABLES, PHONE);
        compact(&s, dense);
        let name = at("fixed-live", "tbody tr:first-child th");
        let [room, eight] = each::<[f64; 2]>(
            &s,
            &name,
            "(() => { const c = getComputedStyle(e); const p = document.createElement('span'); \
             p.style.display = 'inline-block'; p.style.width = '8ch'; e.append(p); \
             const w = p.getBoundingClientRect().width; p.remove(); \
             return [e.getBoundingClientRect().width - parseFloat(c.paddingLeft) - parseFloat(c.paddingRight), w]; })()",
        )[0];
        assert!(
            room >= eight,
            "the name column has {room} px, eight digits are {eight} (compact: {dense})"
        );
        // Where the frame is too narrow it scrolls, the page does not.
        assert!(
            each::<bool>(
                &s,
                &at("fixed-live", ".table-wrap"),
                "e.scrollWidth > e.clientWidth"
            )[0]
        );
        s.assert_no_overflow();
    }
}

#[test]
fn spans_sort_buttons_and_an_empty_table_keep_to_the_columns() {
    let mut s = Session::new();
    for view in [PHONE, DESK] {
        s.open(TABLES, view);
        let edges: Vec<[f64; 2]> = each(
            &s,
            &at("fixed-edges", "thead th"),
            "[e.getBoundingClientRect().left, e.getBoundingClientRect().right]",
        );
        // A long title's button stays in its column.
        let buttons: Vec<[f64; 2]> = each(
            &s,
            &at("fixed-edges", ".table-wrap:first-of-type thead .th-sort"),
            "[e.getBoundingClientRect().left, e.getBoundingClientRect().right]",
        );
        assert!(
            buttons[0][0] >= edges[1][0] - 0.5 && buttons[0][1] <= edges[1][1] + 0.5,
            "the sort button {buttons:?} leaves its column {:?}",
            edges[1]
        );
        // The spanning cell is as wide as the two columns it covers.
        let span: Vec<f64> = each(
            &s,
            &at("fixed-edges", "tbody td[colspan='2']"),
            "e.getBoundingClientRect().width",
        );
        let two = edges[2][1] - edges[1][0];
        assert!((span[0] - two).abs() < 1.0, "{} beside {two}", span[0]);
        // The empty table keeps the same columns.
        let widths: Vec<f64> = each(
            &s,
            &at("fixed-edges", "thead th"),
            "e.getBoundingClientRect().width",
        );
        assert_eq!(widths.len(), 6);
        for at in 0..3 {
            assert!(
                (widths[at] - widths[at + 3]).abs() < 1.0,
                "full and empty: {widths:?}"
            );
        }
        s.assert_no_overflow();
        s.screenshot(&format!("fixed-columns-edges-{}", view.width));
    }
}

#[test]
fn a_stacked_table_has_no_widths_on_a_phone_and_cuts_its_lines() {
    let mut s = Session::new();
    s.open(TABLES, PHONE);
    let frame = at("fixed-stacked", ".table-wrap");
    assert_eq!(
        each::<String>(
            &s,
            &at("fixed-stacked", "colgroup"),
            "getComputedStyle(e).display"
        )[0],
        "none"
    );
    let [wide, room] = each::<[f64; 2]>(&s, &frame, "[e.scrollWidth, e.clientWidth]")[0];
    assert!(wide <= room, "the stacked table is {wide} in {room}");
    // The long name of the third row is cut inside its block.
    let name = at("fixed-stacked", "tbody tr:nth-child(3) th");
    assert!(each::<bool>(&s, &name, "e.scrollWidth > e.clientWidth")[0]);
    // The ring of a button in such a cell is whole: the cell cuts at its own edge, which has room
    // for the ring and its distance around what is in it.
    let around: Vec<f64> = each(
        &s,
        &at("fixed-stacked", "tbody tr:first-child td:nth-child(2)"),
        "(() => { const b = document.createElement('button'); b.textContent = 'x'; e.replaceChildren(b); \
         const c = e.getBoundingClientRect(), r = b.getBoundingClientRect(); \
         return Math.min(r.left - c.left, r.top - c.top, c.bottom - r.bottom); })()",
    );
    assert!(around[0] >= 4.9, "{around:?} px around the button");
    s.assert_no_overflow();
    s.screenshot("fixed-columns-stacked-320");
}

#[test]
fn the_table_twins_have_the_same_columns() {
    let mut s = Session::new();
    let widths = |s: &Session| -> Vec<i64> {
        run(
            s,
            &format!(
                "document.querySelector({}).style.width = '600px'",
                js_string(&at("fixed-nine", ".table-wrap"))
            ),
        );
        each(
            s,
            &at("fixed-nine", "thead th"),
            "Math.round(e.getBoundingClientRect().width)",
        )
    };
    s.open(TABLES, DESK);
    let leptos = widths(&s);
    s.open_page(MAUD, DESK);
    assert_eq!(leptos, widths(&s));
}

// ---- lights ------------------------------------------------------------------------------------

const LIGHT_PARTS: [&str; 8] = [
    ".lamp",
    ".lamp-light",
    ".lamp-name",
    ".lamp-state",
    ".lamp-age",
    ".readout",
    ".next",
    ".below",
];

/// The words the first light of a state shows.
fn word(s: &Session, state: &str) -> String {
    s.text(&at(state, ".lamp-word"))
}

/// Moves the answer through all three, twice, and waits for the time to count: how many
/// layouts, and the words seen.
fn answers(s: &Session, state: &str) -> (usize, Vec<String>) {
    let mut words = vec![word(s, state)];
    watch(s, &all_of(state, &LIGHT_PARTS));
    for _ in 0..6 {
        press(s, &at(state, ".next"));
        s.sleep_ms(120);
        words.push(word(s, state));
    }
    s.sleep_ms(1200);
    let seen = layouts(s);
    words.sort();
    words.dedup();
    (seen, words)
}

#[test]
fn an_answer_moves_nothing_in_either_size() {
    let mut s = Session::new();
    for view in [PHONE, DESK] {
        for high in [false, true] {
            s.open(LIGHTS, view);
            legible(&s, high);
            for state in ["answers", "answers-big", "answers-beside"] {
                let (seen, words) = answers(&s, state);
                assert_eq!(seen, 1, "{state} moved at {} (legible: {high})", view.width);
                assert_eq!(words, ["OPEN", "connected", "not known"], "{state}");
            }
            // The time stands whole.
            assert_fits(&s, &at("answers", ".lamp-age"));
            s.assert_no_overflow();
            s.assert_clean();
            s.screenshot(&format!("answer-lights-{}-{high}", view.width));
        }
    }
}

#[test]
fn a_big_status_light_keeps_its_time_on_one_line_and_its_height() {
    let mut s = Session::new();
    for view in [PHONE, DESK] {
        for look in ["plain", "legible", "forced"] {
            s.forced_colors(look == "forced");
            s.open(LIGHTS, view);
            legible(&s, look == "legible");
            let told = format!("{} px, {look}", view.width);
            watch(
                &s,
                &all_of("status-big", &[".lamp", ".lamp-light", ".next", ".below"]),
            );
            press(&s, &at("status-big", ".next"));
            // The time comes and counts.
            s.sleep_ms(2300);
            assert_eq!(layouts(&s), 1, "moved at {told}");
            let [height, line]: [f64; 2] = each(
                &s,
                &at("status-big", ".lamp-age"),
                "[e.getBoundingClientRect().height, parseFloat(getComputedStyle(e).lineHeight)]",
            )[0];
            assert!(height <= line + 1.0, "the time takes {height} px at {told}");
            assert_fits(&s, &at("status-big", ".lamp-age"));
            s.assert_no_overflow();
            s.assert_clean();
        }
    }
}

/// The control of the test above: without the hidden words a new answer does move something.
#[test]
fn without_the_kept_words_an_answer_would_move() {
    let mut s = Session::new();
    for state in ["answers", "answers-big"] {
        s.open(LIGHTS, PHONE);
        run(
            &s,
            "document.querySelectorAll('.lamp-size').forEach(e => e.style.display = 'none')",
        );
        let (seen, _) = answers(&s, state);
        assert!(seen > 1, "{state}: the watch proves nothing");
    }
}

#[test]
fn the_big_size_is_read_from_afar_and_keeps_its_name_on_a_phone() {
    let mut s = Session::new();
    // clamp(2.75rem, 12vw, 5rem) and clamp(1.5rem, 6vw, 2.5rem) at both widths.
    for (view, light, font) in [(PHONE, 44.0, 24.0), (DESK, 80.0, 40.0)] {
        s.open(LIGHTS, view);
        for state in ["answers-big", "signs-big"] {
            let lights: Vec<f64> = each(
                &s,
                &at(state, ".lamp-light"),
                "e.getBoundingClientRect().height",
            );
            assert!(lights.iter().all(|h| (h - light).abs() < 0.5), "{lights:?}");
            let words: Vec<[String; 2]> = each(
                &s,
                &at(state, ".lamp-state"),
                "[getComputedStyle(e).fontSize, getComputedStyle(e).fontWeight]",
            );
            assert!(
                words
                    .iter()
                    .all(|w| *w == [format!("{font}px"), "700".to_string()]),
                "{words:?}"
            );
            let names: Vec<f64> = each(
                &s,
                &at(state, ".lamp-name"),
                "parseFloat(getComputedStyle(e).fontSize)",
            );
            assert!(names.iter().all(|n| *n >= 16.0), "{names:?}");
        }
        // Larger words in the high legibility mode.
        legible(&s, true);
        let words: Vec<f64> = each(
            &s,
            &at("answers-big", ".lamp.answer .lamp-state"),
            "parseFloat(getComputedStyle(e).fontSize)",
        );
        assert!(words.iter().all(|size| *size > font), "{words:?}");
        s.assert_no_overflow();
    }
}

#[test]
fn a_panel_says_the_word_that_shows() {
    let mut s = Session::new();
    s.open(LIGHTS, DESK);
    let region = at("answers", "[role=status]");
    assert_eq!(s.text(&region), "");
    let shown = |s: &Session, text: &str| {
        s.ax_tree()
            .iter()
            .filter(|n| n.role == "StaticText" && n.name == text)
            .count()
    };
    // Both answers panels hold this word hidden; a screen reader has neither.
    assert_eq!(shown(&s, "no connection to the box"), 0);
    press(&s, &at("answers", ".next"));
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.includes('Gate sensor: OPEN')",
            js_string(&region)
        ),
        4000,
    );
    let said = s.text(&region);
    assert!(said.contains(": no connection to the box"), "{said}");
    assert_eq!(shown(&s, "no connection to the box"), 1);
    s.assert_clean();
}

#[test]
fn the_three_answers_differ_without_colour() {
    let mut s = Session::new();
    for view in [PHONE, PHONE.dark()] {
        s.open(LIGHTS, view);
        s.forced_colors(true);
        for state in ["signs", "signs-big"] {
            // The sign: three drawings, each painted in a colour that is not the ground's.
            let mut signs: Vec<String> = each(&s, &at(state, ".lamp-light svg"), "e.innerHTML");
            signs.sort();
            signs.dedup();
            assert_eq!(signs.len(), 3, "{state}");
            let inked: Vec<bool> = each(
                &s,
                &at(state, ".lamp-light .icon"),
                "(() => { const p = document.createElement('p'); p.style.color = 'Canvas'; \
                 document.body.append(p); const ground = getComputedStyle(p).color; p.remove(); \
                 return getComputedStyle(e).color !== ground; })()",
            );
            assert!(inked.iter().all(|ok| *ok), "{state}: {inked:?}");
            // The edge: solid, double, dashed.
            let edges: Vec<String> = each(
                &s,
                &at(state, ".lamp"),
                "getComputedStyle(e).borderTopStyle + ' ' + getComputedStyle(e).borderTopWidth",
            );
            assert_eq!(edges, ["solid 2px", "double 4px", "dashed 2px"], "{state}");
        }
        s.screenshot(&format!("answer-signs-forced-{}", view.slug()));
        // The high legibility mode: the edges of the other lamps.
        s.forced_colors(false);
        legible(&s, true);
        let edges: Vec<String> = each(
            &s,
            &at("signs", ".lamp"),
            "getComputedStyle(e).borderTopWidth",
        );
        assert_eq!(edges, ["3px", "6px", "3px"]);
        s.screenshot(&format!("answer-signs-legible-{}", view.slug()));
    }
}

#[test]
fn the_light_twins_are_drawn_alike() {
    let mut s = Session::new();
    let boxes = |s: &Session| -> Vec<[i64; 2]> {
        let mut found = Vec::new();
        for state in ["signs", "signs-big"] {
            run(
                s,
                &format!(
                    "document.querySelector({}).style.width = '800px'",
                    js_string(&at(state, ".lamps"))
                ),
            );
            found.extend(each::<[i64; 2]>(
                s,
                &all_of(state, &[".lamp", ".lamp-state", ".lamp-light"]),
                "[Math.round(e.getBoundingClientRect().width), Math.round(e.getBoundingClientRect().height)]",
            ));
        }
        found
    };
    s.open(LIGHTS, DESK);
    let leptos = boxes(&s);
    s.open_page(MAUD, DESK);
    assert_eq!(leptos, boxes(&s));
}

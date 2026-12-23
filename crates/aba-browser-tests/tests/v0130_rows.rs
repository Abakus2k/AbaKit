//! 0.13.0 in headless Chrome under the production CSP, the rows of a status list: a lamp that is a
//! link (one target, named by its name and its word, the name still while it holds the focus, a
//! change said once), a lamp as the line of a fold, and texts of a fixed number of lines that keep
//! their room. The Leptos page is `pages/v0130_rows.rs` of the gallery, the maud twins stand on
//! `/maud/status-rows`.

use aba_browser_tests::{Session, View, js_string};

const PAGE: &str = "/widgets/status-rows";
const MAUD: &str = "/maud/status-rows";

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

/// `script` (a function of the element `e`) for every element at `selector`; at least one.
fn each<T: serde::de::DeserializeOwned>(s: &Session, selector: &str, script: &str) -> Vec<T> {
    let found: Vec<T> = s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => {script})",
        js_string(selector)
    ));
    assert!(!found.is_empty(), "nothing at {selector}");
    found
}

/// The Leptos page says when it is ready; the maud one is as it comes.
fn open(s: &mut Session, page: &str, view: View) {
    if page == MAUD {
        s.open_page(page, view);
    } else {
        s.open(page, view);
    }
}

fn legible(s: &Session, on: bool) {
    if on {
        run(s, "document.documentElement.classList.add('legible')");
    }
}

/// CSS of a test's own (the CSP allows no style element).
fn add_css(s: &Session, css: &str) {
    run(
        s,
        &format!(
            "const css = new CSSStyleSheet(); css.replaceSync({}); \
             document.adoptedStyleSheets = [...document.adoptedStyleSheets, css]",
            js_string(css)
        ),
    );
}

/// A font about a tenth wider than this PC's, as a Linux runner draws.
fn wide_font(s: &Session, on: bool) {
    if on {
        add_css(
            s,
            "* { font-family: \"DejaVu Sans\", Verdana, sans-serif !important; }",
        );
    }
}

/// Starts to record the boxes at `selector` at every frame, from the page's corner.
fn watch(s: &Session, selector: &str) {
    run(
        s,
        &format!(
            "const w = window.__watch = {{ seen: new Set(), on: true }}; \
             const read = () => {{ if (!w.on) return; \
               w.seen.add(JSON.stringify([...document.querySelectorAll({})].map(e => {{ \
                 const r = e.getBoundingClientRect(); \
                 return [r.left + scrollX, r.top + scrollY, r.width, r.height].map(n => Math.round(n * 10)); }}))); \
               requestAnimationFrame(read); }}; \
             read()",
            js_string(selector)
        ),
    );
}

/// The different layouts the watch saw.
fn layouts(s: &Session) -> Vec<String> {
    s.eval("(() => { window.__watch.on = false; return [...window.__watch.seen]; })()")
}

/// Records what the live regions of the state say from now on.
fn listen(s: &Session, state: &str) {
    run(
        s,
        &format!(
            "const said = window.__said = []; \
             document.querySelectorAll({}).forEach(n => new MutationObserver(() => {{ \
               if (n.textContent.trim()) said.push(n.textContent.trim()); }}) \
             .observe(n, {{ childList: true, characterData: true, subtree: true }}))",
            js_string(&at(state, "[role=status]"))
        ),
    );
}

fn said(s: &Session) -> Vec<String> {
    s.eval("window.__said")
}

// ---- the pages ---------------------------------------------------------------------------------

#[test]
fn the_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page(PAGE);
    for view in View::all() {
        s.open_page(MAUD, view);
        s.assert_no_overflow();
        s.assert_clean();
        s.screenshot(&format!("maud-status-rows-{}", view.slug()));
    }
}

#[test]
fn legible_fits_a_phone() {
    let mut s = Session::new();
    for page in [PAGE, MAUD] {
        open(&mut s, page, PHONE);
        legible(&s, true);
        wide_font(&s, true);
        s.assert_no_overflow();
        s.assert_clean();
        s.screenshot(&format!(
            "status-rows-legible-{}",
            if page == MAUD { "maud" } else { "leptos" }
        ));
    }
}

// ---- a lamp that is a link ----------------------------------------------------------------------

/// Whether the points of the link's box near its corners and in its middle all press it.
const PRESSED_EVERYWHERE: &str = "(() => { e.scrollIntoView({ block: 'center' }); \
    const r = e.getBoundingClientRect(); \
    return [[8, 8], [r.width - 8, 8], [r.width / 2, r.height / 2], [8, r.height - 8], [r.width - 8, r.height - 8]] \
      .every(([x, y]) => { const hit = document.elementFromPoint(r.left + x, r.top + y); \
        return !!hit && hit.closest('a') === e; }) && r.height >= 44; })()";

#[test]
fn a_press_anywhere_on_a_linked_lamps_row_leads_there() {
    let mut s = Session::new();
    for page in [PAGE, MAUD] {
        for view in [PHONE, DESK] {
            for big in [false, true] {
                open(&mut s, page, view);
                legible(&s, big);
                let links = at("lamp-links", "a.lamp");
                assert_eq!(s.count(&links), 2);
                for whole in each::<bool>(&s, &links, PRESSED_EVERYWHERE) {
                    assert!(whole, "{page} at {}: not one target", view.width);
                }
                s.assert_clean();
                // Opened anew for each press: a page's router keeps the address it went to.
                for (nth, to) in [(1, "#led-to-backup"), (2, "#led-to-gate")] {
                    let link = format!("{links}:nth-of-type({nth})");
                    for part in [".lamp-light", ".lamp-state"] {
                        open(&mut s, page, view);
                        legible(&s, big);
                        s.click(&format!("{link} {part}"));
                        s.wait_until(&format!("location.hash === {}", js_string(to)), 3000);
                        s.assert_clean();
                    }
                }
            }
        }
    }
}

#[test]
fn a_linked_lamp_is_named_by_name_and_word_and_stands_still_while_focused() {
    let mut s = Session::new();
    for view in [PHONE, DESK] {
        for big in [false, true] {
            s.open(PAGE, view);
            legible(&s, big);
            let link = at("lamp-links", "a.lamp:nth-of-type(1)");
            let word = at("lamp-links", "a.lamp:nth-of-type(1) .lamp-state");
            let next = at("lamp-links", ".next");
            let node = s.ax_of(&link);
            assert_eq!(
                (node.role.as_str(), node.name.as_str()),
                ("link", "Backup, OK")
            );
            assert_eq!(
                s.ax_of(&at("lamp-links", "a.lamp:nth-of-type(2)")).name,
                "Gate, shut"
            );
            // Without the focus the name follows the lamp.
            press(&s, &next);
            s.wait_until(
                &format!(
                    "document.querySelector({}).getAttribute('aria-label') === 'Backup, Caution'",
                    js_string(&link)
                ),
                5000,
            );
            // With it the name stands, however long, while the lamp shows the new word.
            s.focus(&link);
            press(&s, &next);
            s.sleep_ms(2600);
            assert_eq!(s.text(&word).trim(), "No connection to the box in the shed");
            assert_eq!(s.ax_of(&link).name, "Backup, Caution");
            assert_eq!(s.attr(&link, "class").as_deref(), Some("lamp warning"));
            // The focus ring shows on a warning lamp too, outside its edge.
            let ring: Vec<String> = each(
                &s,
                &link,
                "[getComputedStyle(e).outlineStyle, getComputedStyle(e).outlineWidth, \
                  getComputedStyle(e).outlineOffset].join(' ')",
            );
            assert_eq!(ring[0], "solid 3px 2px");
            // As the focus goes the name is made current.
            run(&s, "document.activeElement.blur()");
            assert_eq!(
                s.ax_of(&link).name,
                "Backup, No connection to the box in the shed"
            );
            s.assert_clean();
        }
    }
}

#[test]
fn an_announcing_linked_lamp_says_a_change_once_beside_the_link() {
    let mut s = Session::new();
    for view in [PHONE, DESK] {
        for big in [false, true] {
            s.open(PAGE, view);
            legible(&s, big);
            assert_eq!(s.count(&at("lamp-announce", ".lamp-row > a.lamp")), 1);
            assert_eq!(
                s.count(&at("lamp-announce", ".lamp-row > a.lamp + [role=status]")),
                1
            );
            assert_eq!(s.count(&at("lamp-announce", "a.lamp [role=status]")), 0);
            // A panel that says nothing has no region, so its links none either.
            assert_eq!(s.count(&at("lamp-links", "[role=status]")), 0);
            listen(&s, "lamp-announce");
            press(&s, &at("lamp-announce", ".next"));
            s.sleep_ms(2500);
            assert_eq!(said(&s), ["Pump: Caution"]);
            s.assert_clean();
        }
    }
}

#[test]
fn a_linked_lamp_whose_address_changes_stays_the_same_element_with_the_focus() {
    let mut s = Session::new();
    s.open(PAGE, PHONE);
    let link = at("lamp-announce", "a.lamp");
    assert_eq!(s.attr(&link, "href").as_deref(), Some("#led-to-pump-0"));
    s.focus(&link);
    run(&s, "window.__link = document.activeElement");
    press(&s, &at("lamp-announce", ".next"));
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('href') === '#led-to-pump-1'",
            js_string(&link)
        ),
        3000,
    );
    let same: bool = s.eval("window.__link === document.activeElement");
    assert!(same, "the link was drawn anew and lost the focus");
    s.assert_clean();
}

// ---- a lamp as the line of a fold ---------------------------------------------------------------

fn is_open(s: &Session, id: &str) -> bool {
    s.eval(&format!("document.getElementById({}).open", js_string(id)))
}

#[test]
fn a_fold_with_a_lamp_opens_by_press_enter_and_space_and_stays_open() {
    let mut s = Session::new();
    for page in [PAGE, MAUD] {
        for view in [PHONE, DESK] {
            open(&mut s, page, view);
            for id in ["fold-backup", "fold-gate"] {
                let summary = format!("#{id} > summary");
                assert!(!is_open(&s, id));
                // A press on the lamp itself, not only beside it.
                s.click(&format!("{summary} .lamp-state"));
                assert!(is_open(&s, id), "{page}: a press opens {id}");
                s.focus(&summary);
                s.press("Enter");
                assert!(!is_open(&s, id), "{page}: Enter closes {id}");
                s.press(" ");
                assert!(is_open(&s, id), "{page}: Space opens {id}");
                for high in each::<bool>(&s, &summary, "e.getBoundingClientRect().height >= 44") {
                    assert!(high, "{id}: the line is below 44 px");
                }
                // Nothing in the line is a target or a voice of its own.
                assert_eq!(
                    s.count(&format!(
                        "{summary} a, {summary} button, {summary} [role], {summary} div"
                    )),
                    0
                );
            }
            if page == PAGE {
                for _ in 0..3 {
                    press(&s, &at("lamp-folds", ".next"));
                    s.sleep_ms(100);
                    assert!(is_open(&s, "fold-backup") && is_open(&s, "fold-gate"));
                }
            }
            s.assert_clean();
        }
    }
}

#[test]
fn the_line_of_a_fold_is_named_by_name_and_word_without_the_time() {
    let mut s = Session::new();
    s.open(PAGE, PHONE);
    let summary = "#fold-backup > summary";
    let name = s.ax_of(summary).name;
    assert!(name.contains("Backup") && name.contains("OK"), "{name}");
    // After a change the lamp counts the time, for the eye: the name holds the new word only.
    press(&s, &at("lamp-folds", ".next"));
    s.wait_until(
        "!!document.querySelector('#fold-backup > summary .lamp-age')",
        3000,
    );
    let shown = s.text("#fold-backup > summary .lamp-age");
    assert!(shown.starts_with("for "), "{shown}");
    let name = s.ax_of(summary).name;
    assert!(name.contains("Caution") && !name.contains("for "), "{name}");
    let gate = s.ax_of("#fold-gate > summary").name;
    assert!(
        gate.contains("Gate sensor") && gate.contains("OPEN") && !gate.contains("connected"),
        "{gate}"
    );
}

const FOLD_PARTS: [&str; 5] = [
    "details",
    "summary",
    "summary .lamp",
    "summary .lamp-light",
    ".below",
];

#[test]
fn no_state_word_or_time_moves_the_line_of_a_fold() {
    let mut s = Session::new();
    for view in [PHONE, DESK] {
        for (big, wide) in [(false, false), (true, false), (false, true), (true, true)] {
            s.open(PAGE, view);
            legible(&s, big);
            wide_font(&s, wide);
            s.sleep_ms(100);
            watch(&s, &all_of("lamp-folds", &FOLD_PARTS));
            // Every state, the long word and the time that comes with the first change.
            for _ in 0..5 {
                press(&s, &at("lamp-folds", ".next"));
                s.sleep_ms(120);
            }
            let seen = layouts(&s);
            assert_eq!(
                seen.len(),
                1,
                "moved at {} (legible {big}, wide {wide}): {seen:#?}",
                view.width
            );
            s.assert_no_overflow();
            s.assert_clean();
        }
    }
}

#[test]
fn no_state_word_moves_what_follows_a_bare_lamp_beside_a_text() {
    let mut s = Session::new();
    for view in [PHONE, DESK] {
        for (big, wide) in [(false, false), (true, false), (false, true), (true, true)] {
            s.open(PAGE, view);
            legible(&s, big);
            wide_font(&s, wide);
            s.sleep_ms(100);
            watch(
                &s,
                &all_of("lamp-beside", &[".lamp", ".lamp-light", ".next", ".below"]),
            );
            for _ in 0..5 {
                press(&s, &at("lamp-beside", ".next"));
                s.sleep_ms(120);
            }
            let seen = layouts(&s);
            assert_eq!(
                seen.len(),
                1,
                "moved at {} (legible {big}, wide {wide}): {seen:#?}",
                view.width
            );
            s.assert_no_overflow();
            s.assert_clean();
        }
    }
}

#[test]
fn a_long_word_of_a_bare_answer_ends_in_an_ellipsis() {
    let mut s = Session::new();
    s.open(PAGE, PHONE);
    // The second press of the state is a yes, with its long word.
    press(&s, &at("lamp-beside", ".next"));
    s.sleep_ms(150);
    let word = at("lamp-beside", ".lamp.answer .lamp-word");
    let cut: Vec<String> = each(
        &s,
        &word,
        "(() => { const c = getComputedStyle(e); const lamp = e.closest('.lamp').getBoundingClientRect(); \
           return [c.textOverflow, c.overflowX, String(e.scrollWidth > e.clientWidth), \
             String(e.getBoundingClientRect().right <= lamp.right + 0.5)].join(' '); })()",
    );
    assert_eq!(cut, ["ellipsis hidden true true"]);
    s.screenshot("status-rows-long-answer");
    s.assert_clean();
}

#[test]
fn a_bare_lamp_has_no_edge_and_no_room_in_any_look_and_still_tells_its_state() {
    let mut s = Session::new();
    for page in [PAGE, MAUD] {
        for look in ["plain", "legible", "forced"] {
            open(&mut s, page, PHONE);
            legible(&s, look == "legible");
            s.forced_colors(look == "forced");
            // Through every state where the page can: a warning has the most of its own.
            let steps = if page == PAGE { 5 } else { 1 };
            for _ in 0..steps {
                for box_of in each::<String>(
                    &s,
                    "span.lamp.bare",
                    "(() => { const c = getComputedStyle(e); return [c.borderTopWidth, c.borderLeftWidth, \
                      c.paddingTop, c.paddingLeft, c.minHeight].join(' '); })()",
                ) {
                    assert_eq!(box_of, "0px 0px 0px 0px 0px", "{page}, {look}");
                }
                // The word and the drawing of the state show.
                for told in each::<bool>(
                    &s,
                    "span.lamp.bare",
                    "(() => { const word = e.querySelector('.lamp-state'); \
                      const mark = e.querySelector('.lamp-light svg'); \
                      return word.getBoundingClientRect().width > 0 && word.textContent.trim() !== '' \
                        && mark.getBoundingClientRect().width > 0; })()",
                ) {
                    assert!(told, "{page}, {look}");
                }
                if page == PAGE {
                    press(&s, &at("lamp-folds", ".next"));
                }
            }
            s.screenshot(&format!(
                "status-rows-bare-{look}-{}",
                if page == MAUD { "maud" } else { "leptos" }
            ));
            s.forced_colors(false);
            s.assert_clean();
        }
    }
}

// ---- texts of a fixed number of lines -----------------------------------------------------------

/// The heights of the elements at `selector`, to a tenth of a px.
fn heights(s: &Session, selector: &str) -> Vec<i64> {
    each(
        s,
        selector,
        "Math.round(e.getBoundingClientRect().height * 10)",
    )
}

/// Within a px of each other: the last row has no rule under it.
fn all_equal(values: &[i64]) -> bool {
    let (low, high) = (values.iter().min(), values.iter().max());
    high.zip(low).is_some_and(|(high, low)| high - low <= 10)
}

/// The rows of two lines, and what holds their texts (which has no rule under it).
const ROWS: &str = ".rows:not(.fours) > .row";
const ROW_PARTS: [&str; 4] = [".row", ".row-meta", ".row-title", ".below"];

/// Every row gets each of the texts in turn.
fn cycle(s: &Session, state: &str) {
    for _ in 0..4 {
        press(s, &at(state, ".next"));
        s.sleep_ms(80);
    }
}

#[test]
fn rows_of_two_lines_are_equally_high_whatever_their_text_and_nothing_moves() {
    let mut s = Session::new();
    for view in [PHONE, DESK] {
        for (big, wide) in [(false, false), (true, false), (false, true), (true, true)] {
            s.open(PAGE, view);
            legible(&s, big);
            wide_font(&s, wide);
            s.sleep_ms(100);
            let mains = heights(&s, &at("row-lines", ".rows:not(.fours) .row-main"));
            assert!(mains.windows(2).all(|pair| pair[0] == pair[1]), "{mains:?}");
            let rows = heights(&s, &at("row-lines", ROWS));
            assert_eq!(rows.len(), 4);
            assert!(
                all_equal(&rows),
                "{} (legible {big}, wide {wide}): {rows:?}",
                view.width
            );
            watch(&s, &all_of("row-lines", &ROW_PARTS));
            cycle(&s, "row-lines");
            let seen = layouts(&s);
            assert_eq!(
                seen.len(),
                1,
                "moved at {} (legible {big}, wide {wide}): {seen:#?}",
                view.width
            );
            s.assert_no_overflow();
            s.assert_clean();
        }
    }
}

/// The control of the test above: without the kept room the same texts move the rows.
#[test]
fn without_the_kept_room_the_rows_move() {
    let mut s = Session::new();
    s.open(PAGE, PHONE);
    add_css(&s, ".lines-2 { height: auto !important; }");
    s.sleep_ms(100);
    watch(&s, &all_of("row-lines", &ROW_PARTS));
    cycle(&s, "row-lines");
    assert!(layouts(&s).len() > 1, "the watch proves nothing");
}

#[test]
fn one_to_four_lines_are_that_high_and_cut_and_the_whole_text_is_there() {
    let mut s = Session::new();
    for big in [false, true] {
        s.open(PAGE, PHONE);
        legible(&s, big);
        for (nth, lines) in [(1, 1.0), (2, 3.0), (3, 4.0)] {
            let meta = at(
                "row-lines",
                &format!(".fours > .row:nth-child({nth}) .row-meta"),
            );
            // The press that brought the first rows the long text brought it here too.
            let got: Vec<f64> = each(
                &s,
                &meta,
                "e.getBoundingClientRect().height / parseFloat(getComputedStyle(e).lineHeight)",
            );
            assert!(
                (got[0] - lines).abs() < 0.05,
                "{lines} lines, got {}",
                got[0]
            );
            assert!(
                each::<bool>(
                    &s,
                    &meta,
                    "e.scrollHeight > e.clientHeight || e.scrollWidth > e.clientWidth"
                )[0],
                "{lines} lines: not cut"
            );
            let whole = s.text(&meta);
            assert!(whole.ends_with("on the other machine."), "{whole}");
            assert_eq!(s.attr(&meta, "title").as_deref(), Some(whole.as_str()));
        }
        // An empty line is there, without a title.
        let empty = at(
            "row-lines",
            ".rows:not(.fours) > .row:nth-child(1) .row-meta",
        );
        assert_eq!(s.text(&empty), "");
        assert_eq!(s.attr(&empty, "title"), None);
        s.assert_clean();
    }
}

#[test]
fn cells_of_fixed_lines_are_equally_high_and_move_nothing_stacked_too() {
    let mut s = Session::new();
    for view in [PHONE, DESK] {
        for (big, wide) in [(false, false), (true, false), (false, true), (true, true)] {
            for state in ["table-lines", "table-lines-stacked"] {
                s.open(PAGE, view);
                legible(&s, big);
                wide_font(&s, wide);
                s.sleep_ms(100);
                let told = format!("{state} at {} (legible {big}, wide {wide})", view.width);
                let rows = heights(&s, &at(state, "tbody tr"));
                assert!(all_equal(&rows), "{told}: {rows:?}");
                assert!(all_equal(&heights(&s, &at(state, "td .lines-2"))), "{told}");
                watch(
                    &s,
                    &all_of(state, &["tbody tr", "tbody td", "tbody th", ".below"]),
                );
                cycle(&s, state);
                let seen = layouts(&s);
                assert_eq!(seen.len(), 1, "moved, {told}: {seen:#?}");
                s.assert_no_overflow();
                s.assert_clean();
            }
        }
    }
    // Stacked on a phone each cell still has its title above it and its role.
    s.open(PAGE, PHONE);
    let cell = at(
        "table-lines-stacked",
        "tbody tr:first-child td:nth-child(2)",
    );
    assert_eq!(s.attr(&cell, "role").as_deref(), Some("cell"));
    assert_eq!(s.attr(&cell, "data-label").as_deref(), Some("Detail"));
    assert_eq!(
        each::<String>(&s, &cell, "getComputedStyle(e, '::before').content")[0],
        "\"Detail\""
    );
}

#[test]
fn the_maud_rows_and_cells_are_equally_high() {
    let mut s = Session::new();
    for view in [PHONE, DESK] {
        for big in [false, true] {
            open(&mut s, MAUD, view);
            legible(&s, big);
            let rows = heights(&s, &at("row-lines", ".row"));
            assert!(all_equal(&rows), "{} {big}: {rows:?}", view.width);
            for state in ["table-lines", "table-lines-stacked"] {
                let cells = heights(&s, &at(state, "tbody tr"));
                assert!(all_equal(&cells), "{state} {} {big}: {cells:?}", view.width);
            }
            s.assert_clean();
        }
    }
}

//! 0.11.0: data widgets in headless Chrome under the production CSP: rows that keep their record
//! (focus, typed text, open folds) through inserts, sorts and a live feed; Markdown tables that
//! stay in their frame, with row headers and two footnoted blocks; meters and bars without a
//! value text, the same in both twins; and the maud table without rows. The Leptos pages are
//! `pages/v0110_data.rs` of the gallery, the maud twins stand on `/maud/data-texts`.

use aba_browser_tests::{Session, View, js_string};

const ROWS: &str = "/data/kept-rows";
const DAYS: &str = "/data/kept-days";
const MARKDOWN: &str = "/data/markdown-tables";
const METERS: &str = "/data/meter-texts";
const MAUD: &str = "/maud/data-texts";
const TABLE: &str = "[data-state='kept-table']";
const EN: View = View::desktop().lang("en");

fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

/// Runs a press by script: a click that does not move the focus, as a change from elsewhere (a
/// server's push, a timer) does not.
fn script_click(s: &Session, selector: &str) {
    let _: bool = s.eval(&format!(
        "(() => {{ document.querySelector({}).click(); return true; }})()",
        js_string(selector)
    ));
}

/// Focuses the button whose text is `text`.
fn focus_button(s: &Session, text: &str) {
    let _: bool = s.eval(&format!(
        "(() => {{ [...document.querySelectorAll('button')].find(b => b.textContent.trim() === {}).focus(); return true; }})()",
        js_string(text)
    ));
}

/// The text of the focused element, and the name in the first cell of its row.
fn focused_record(s: &Session) -> (String, String) {
    let pair: Vec<String> = s.eval(
        "(() => { const e = document.activeElement; const row = e && e.closest('tr'); \
         return [e ? (e.tagName === 'BODY' ? 'BODY' : e.textContent.trim()) : '', \
                 row ? row.cells[0].textContent.trim() : '']; })()",
    );
    (pair[0].clone(), pair[1].clone())
}

/// The names in the first cells of the table's body, top down.
fn names(s: &Session) -> Vec<String> {
    s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => e.textContent.trim())",
        js_string(&format!("{TABLE} tbody tr th"))
    ))
}

/// The cells of the record `name`: its count, its note and whether its fold is open.
fn record(s: &Session, name: &str) -> (String, String, bool) {
    let found: (String, String, bool) = s.eval(&format!(
        "(() => {{ const row = [...document.querySelectorAll({rows})].find(r => r.cells[0].textContent.trim() === {name}); \
         return [row.cells[1].textContent.trim(), row.querySelector('input').value, row.querySelector('details').open]; }})()",
        rows = js_string(&format!("{TABLE} tbody tr")),
        name = js_string(name)
    ));
    found
}

#[test]
fn the_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    for page in [ROWS, DAYS, MARKDOWN, METERS] {
        s.check_page(page);
    }
    for view in View::all() {
        s.open_page(MAUD, view);
        s.assert_no_overflow();
        s.assert_clean();
    }
}

#[test]
fn a_focused_row_button_stays_with_its_record() {
    let mut s = Session::new();
    s.open(ROWS, EN);
    assert_eq!(names(&s), ["Rope", "Buoy", "Shackle"]);
    focus_button(&s, "Use Buoy");
    script_click(&s, ".add");
    s.wait_until(
        "document.querySelectorAll('[data-state=kept-table] tbody tr').length === 4",
        2000,
    );
    assert_eq!(names(&s), ["Anchor", "Rope", "Buoy", "Shackle"]);
    assert_eq!(focused_record(&s), ("Use Buoy".into(), "Buoy".into()));
    s.press("Enter");
    s.wait_until(
        "document.querySelector('[data-used]').textContent === 'Buoy'",
        2000,
    );

    // The order turns round: rows move in the document, the focus goes with its record.
    script_click(&s, ".turn");
    s.wait_until(
        "document.querySelector('[data-state=kept-table] tbody th').textContent.trim() === 'Shackle'",
        2000,
    );
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Use Buoy'",
        2000,
    );
    for name in ["Use Shackle", "Use Anchor"] {
        focus_button(&s, name);
        script_click(&s, ".turn");
        s.wait_until(
            &format!(
                "document.activeElement.textContent.trim() === {}",
                js_string(name)
            ),
            2000,
        );
    }

    // A sort by the header moves rows too.
    focus_button(&s, "Use Rope");
    let header = format!("{TABLE} button.th-sort");
    for first in ["Anchor", "Buoy"] {
        script_click(&s, &header);
        s.wait_until(
            &format!(
                "document.querySelector('[data-state=kept-table] tbody th').textContent.trim() === {}",
                js_string(first)
            ),
            2000,
        );
        assert_eq!(focused_record(&s), ("Use Rope".into(), "Rope".into()));
    }

    // The first row goes; the others stay what they were.
    script_click(&s, ".drop");
    s.wait_until(
        "document.querySelectorAll('[data-state=kept-table] tbody tr').length === 3",
        2000,
    );
    assert_eq!(focused_record(&s), ("Use Rope".into(), "Rope".into()));
    s.assert_clean();
}

#[test]
fn a_typed_text_and_an_open_fold_stay_with_their_record() {
    let mut s = Session::new();
    s.open(ROWS, EN);
    s.focus("[aria-label='Note for Shackle']");
    s.type_text("count twice");
    script_click(&s, &format!("{TABLE} tbody tr:nth-child(3) summary"));
    assert_eq!(
        record(&s, "Shackle"),
        ("10".into(), "count twice".into(), true)
    );
    script_click(&s, ".add");
    script_click(&s, ".tick");
    script_click(&s, ".turn");
    s.wait_until(
        "document.querySelector('[data-state=kept-table] tbody th').textContent.trim() === 'Shackle'",
        2000,
    );
    assert_eq!(
        record(&s, "Shackle"),
        ("11".into(), "count twice".into(), true)
    );
    assert_eq!(record(&s, "Buoy"), ("31".into(), String::new(), false));
    // The row's class follows its value.
    assert_eq!(s.count(&format!("{TABLE} tbody tr.plenty")), 1);
    for _ in 0..6 {
        script_click(&s, ".tick");
    }
    s.wait_until(
        "document.querySelectorAll('[data-state=kept-table] tbody tr.plenty').length === 2",
        2000,
    );

    // Emptied and filled again.
    script_click(&s, ".clear");
    s.wait_until(
        &format!(
            "document.querySelector({}) !== null",
            js_string(&format!("{TABLE} td.table-empty"))
        ),
        2000,
    );
    script_click(&s, ".add");
    s.wait_until(
        "document.querySelectorAll('[data-state=kept-table] tbody tr').length === 1",
        2000,
    );
    assert!(!s.exists(&format!("{TABLE} td.table-empty")));
    s.assert_clean();
}

#[test]
fn a_live_table_changes_in_place() {
    let mut s = Session::new();
    s.open(ROWS, EN);
    let _: bool = s.eval(
        "(() => { const body = document.querySelector('[data-state=kept-table] tbody'); \
         window.__rows = [...body.querySelectorAll('tr, td, th, button, input, details')]; \
         window.__moved = 0; \
         new MutationObserver(list => { for (const m of list) { \
           for (const n of [...m.addedNodes, ...m.removedNodes]) if (n.nodeType === 1) window.__moved++; } }) \
         .observe(body, { childList: true, subtree: true }); return true; })()",
    );
    focus_button(&s, "Use Shackle");
    script_click(&s, ".feed");
    s.wait_until(
        "+document.querySelector('[data-state=kept-table] tbody tr td').textContent >= 30",
        5000,
    );
    script_click(&s, ".feed");
    assert_eq!(focused_record(&s), ("Use Shackle".into(), "Shackle".into()));
    let kept: bool = s.eval(
        "window.__rows.every(e => e.isConnected) && \
         document.querySelectorAll('[data-state=kept-table] tbody tr, [data-state=kept-table] tbody td, [data-state=kept-table] tbody th, [data-state=kept-table] tbody button, [data-state=kept-table] tbody input, [data-state=kept-table] tbody details').length === window.__rows.length",
    );
    assert!(kept, "the rows and their controls are the same elements");
    let moved: u32 = s.eval("window.__moved");
    assert_eq!(moved, 0, "no element was added or taken out");
    s.assert_clean();
}

#[test]
fn a_day_list_keeps_the_focus_in_its_row() {
    let mut s = Session::new();
    s.open(DAYS, EN);
    let focused = "document.activeElement.textContent.trim()";
    focus_button(&s, "Washed the deck");
    let count = "document.querySelectorAll('[data-state=days-list] li').length";
    script_click(&s, ".add-row");
    s.wait_until(&format!("{count} === 4"), 2000);
    script_click(&s, ".add-day");
    s.wait_until(&format!("{count} === 5"), 2000);
    assert_eq!(s.eval::<String>(focused), "Washed the deck");
    s.press("Enter");
    s.wait_until(
        "document.querySelector('[data-used]').textContent === 'Washed the deck'",
        2000,
    );
    for name in ["Washed the deck", "Took stock", "Filled the tank"] {
        focus_button(&s, name);
        script_click(&s, ".turn");
        s.wait_until(&format!("{focused} === {}", js_string(name)), 2000);
    }
    assert_eq!(s.count("[data-state='days-list'] .day-group"), 3);
    s.assert_clean();
}

/// The width of what `selector` finds first.
fn width(s: &Session, selector: &str) -> f64 {
    s.eval(&format!(
        "document.querySelector({}).getBoundingClientRect().width",
        js_string(selector)
    ))
}

#[test]
fn a_markdown_table_stays_in_its_frame_on_a_small_phone() {
    let mut s = Session::new();
    let view = View::small_phone().lang("en");
    s.open(MARKDOWN, view);
    // The hint after the link in the far cell is placed in the frame, not on the page.
    assert!(s.exists(&at("md-links", "td .sr-only")));
    s.assert_no_overflow();
    let scrolls: bool = s.eval(
        "(() => { const t = document.querySelector('[data-state=md-links] table'); return t.scrollWidth > t.clientWidth; })()",
    );
    assert!(scrolls, "the table scrolls in its frame");

    // Row headers: the whole first column keeps its width and its place while the rest scrolls.
    let head = at("md-rules", "thead th:first-child");
    let first = at("md-rules", "tbody th");
    let em: f64 = s.eval(&format!(
        "parseFloat(getComputedStyle(document.querySelector({})).fontSize)",
        js_string(&first)
    ));
    let before = width(&s, &first);
    assert!(before >= 8.0 * em - 0.5, "{before} at {em}");
    assert!((width(&s, &head) - before).abs() < 0.5);
    let scrolled: f64 = s.eval(
        "(() => { const t = document.querySelector('[data-state=md-rules] table'); t.scrollLeft = 1000; return t.scrollLeft; })()",
    );
    assert!(scrolled > 0.0, "the other columns scroll");
    assert!((width(&s, &first) - before).abs() < 0.5);
    // Head and names stay at the frame's start; the last column has come into view beside them.
    for cell in [&head, &first] {
        let off: f64 = s.eval(&format!(
            "document.querySelector({}).getBoundingClientRect().left - document.querySelector('[data-state=md-rules] table').getBoundingClientRect().left",
            js_string(cell)
        ));
        assert!(off.abs() < 1.5, "{cell} is {off} px from the frame's start");
    }
    let last_seen: bool = s.eval(
        "(() => { const t = document.querySelector('[data-state=md-rules] table'); \
         const cell = t.querySelector('tbody tr td:last-child').getBoundingClientRect(); \
         const head = t.querySelector('tbody th').getBoundingClientRect(); \
         return cell.right <= t.getBoundingClientRect().right + 1 && cell.left >= head.right - 1; })()",
    );
    assert!(last_seen);
    s.assert_no_overflow();
    s.screenshot("markdown-tables-320");

    // The table is still a table to a screen reader, with its row headers.
    s.assert_ax("rowheader", "Engine warm");
    s.assert_ax("columnheader", "Condition");
    assert_eq!(s.ax_of(&at("md-rules", "table")).role, "table");
    assert_eq!(s.ax_of(&at("md-plain", "table")).role, "table");
    assert_eq!(s.ax_of(&at("md-plain", "tbody td")).role, "cell");
    assert_eq!(s.ax_of(&first).role, "rowheader");
    s.open_page(MAUD, view);
    s.assert_no_overflow();
    assert!(width(&s, &first) >= 8.0 * em - 0.5);
    s.assert_ax("rowheader", "Engine warm");
    s.assert_clean();
}

#[test]
fn two_footnoted_blocks_have_ids_of_their_own() {
    let mut s = Session::new();
    for (page, second) in [(MARKDOWN, "two"), (MAUD, "2")] {
        if page == MAUD {
            s.open_page(page, EN);
        } else {
            s.open(page, EN);
        }
        let ids: Vec<String> = s.eval(
            "[...document.querySelectorAll('[data-state=md-two-notes] [id]')].map(e => e.id)",
        );
        let unique: std::collections::BTreeSet<_> = ids.iter().collect();
        assert_eq!(ids.len(), 4, "{ids:?}");
        assert_eq!(unique.len(), 4, "{ids:?}");
        // The second block's reference leads to the second block's note.
        let target: String = s.eval(
            "(() => { const a = document.querySelectorAll('[data-state=md-two-notes] sup.footnote-reference a')[1]; \
             const note = document.getElementById(a.getAttribute('href').slice(1)); \
             return note.id + ' ' + note.textContent.replace(/\\s+/g, ' ').trim(); })()",
        );
        assert_eq!(
            target,
            format!("md-{second}-fn-1 1 Checked on day 2."),
            "{page}"
        );
        s.assert_clean();
    }
}

/// What every meter and bar of the text states shows and says: the value text beside it and its
/// `aria-valuetext`.
fn texts(s: &Session) -> Vec<String> {
    s.eval(
        "[...document.querySelectorAll('[data-state^=texts-] .progress-row')].map(row => { \
           const bar = row.querySelector('meter, progress'); \
           const shown = row.querySelector('.progress-value'); \
           return [bar.tagName, shown ? shown.textContent : '-', bar.getAttribute('aria-valuetext')].join(' '); })",
    )
}

#[test]
fn a_meter_without_a_value_text_reads_the_same_in_both_twins() {
    let mut s = Session::new();
    for (lang, share) in [("en", "0.3"), ("de", "0,3")] {
        let view = View::desktop().lang(lang);
        s.open(METERS, view);
        let leptos = texts(&s);
        assert_eq!(leptos[0], format!("METER {share} {share}"));
        assert_eq!(leptos[1], "PROGRESS 30\u{a0}% 30\u{a0}%");
        assert_eq!(leptos.len(), 6, "{leptos:?}");
        assert!(leptos.iter().all(|t| !t.contains("NaN")), "{leptos:?}");
        // The plain label is the name, the markup is what is seen.
        let name = s.ax_of(&at("texts-markup", "meter")).name;
        assert_eq!(name, "Mass flow");
        assert_eq!(s.ax_of(&at("texts-markup", "progress")).name, "Mass filled");
        assert!(s.exists(&at("texts-markup", ".progress-label sub")));
        s.open_page(MAUD, view);
        assert_eq!(texts(&s), leptos, "{lang}");
        assert_eq!(s.ax_of(&at("texts-markup", "meter")).name, "Mass flow");
        assert_eq!(s.ax_of(&at("texts-markup", "progress")).name, "Mass filled");
        s.assert_clean();
    }
    // The text follows a changed value.
    s.open(METERS, EN);
    script_click(&s, &at("texts-meter", "button"));
    s.wait_until(
        "document.querySelector('[data-state=texts-meter] .progress-value').textContent === '0.33'",
        2000,
    );
}

#[test]
fn the_maud_table_without_rows_says_so() {
    let mut s = Session::new();
    for (lang, text) in [("en", "Nothing to show"), ("de", "Nichts zu zeigen")] {
        s.open_page(MAUD, View::phone().lang(lang));
        assert_eq!(s.text(&at("texts-empty", "td.table-empty")), text);
        assert_eq!(
            s.attr(&at("texts-empty", "td.table-empty"), "colspan")
                .as_deref(),
            Some("2")
        );
    }
}

// ---- what the review of 0.11.0 found ----------------------------------------------------------

#[test]
fn a_cell_keeps_its_state_while_another_row_changes() {
    let mut s = Session::new();
    s.open(ROWS, EN);
    let mine = |name: &str| format!("[data-state=kept-versioned] [aria-label='Mine for {name}']");
    for name in ["Rope", "Buoy"] {
        script_click(&s, &mine(name));
    }
    assert_eq!(s.text(&mine("Buoy")), "1");
    // The first row's record changes: its cells are drawn again, the others stay as they are.
    script_click(&s, ".tick-first");
    s.wait_until(
        "document.querySelector('[data-state=kept-versioned] tbody tr td').textContent === '21'",
        2000,
    );
    assert_eq!(
        s.text(&mine("Buoy")),
        "1",
        "an unchanged row was drawn again"
    );
    assert_eq!(s.text(&mine("Rope")), "0");
    s.assert_clean();
}

#[test]
fn a_removed_row_passes_its_focus_on() {
    let mut s = Session::new();
    s.open(ROWS, EN);
    let rows = "document.querySelectorAll('[data-state=kept-table] tbody tr').length";
    focus_button(&s, "Use Rope");
    script_click(&s, ".drop");
    s.wait_until(&format!("{rows} === 2"), 2000);
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Use Buoy'",
        2000,
    );
    script_click(&s, ".drop");
    s.wait_until(&format!("{rows} === 1"), 2000);
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Use Shackle'",
        2000,
    );
    // The last one: the table's frame takes it.
    script_click(&s, ".drop");
    s.wait_until(
        "document.activeElement.classList.contains('table-wrap') \
         && !!document.activeElement.closest('[data-state=kept-table]')",
        2000,
    );
    s.assert_clean();
}

#[test]
fn a_day_list_passes_the_focus_on_when_rows_and_days_go() {
    let mut s = Session::new();
    s.open(DAYS, EN);
    let count = "document.querySelectorAll('[data-state=days-list] li').length";
    let focused = "document.activeElement.textContent.trim()";
    focus_button(&s, "Checked the lines");
    script_click(&s, ".drop-row");
    s.wait_until(&format!("{count} === 2"), 2000);
    s.wait_until(&format!("{focused} === 'Filled the tank'"), 2000);
    script_click(&s, ".drop-day");
    s.wait_until(&format!("{count} === 1"), 2000);
    s.wait_until(&format!("{focused} === 'Washed the deck'"), 2000);
    script_click(&s, ".drop-day");
    s.wait_until(
        "document.activeElement.classList.contains('day-groups')",
        2000,
    );
    s.assert_clean();
}

#[test]
fn a_focused_link_is_not_left_under_the_row_header_column() {
    let mut s = Session::new();
    s.open(MARKDOWN, View::small_phone().lang("en"));
    // A link in the first of the columns that scroll, then the table scrolled until the link is
    // inside the frame but behind the sticky column.
    let under: bool = s.eval(
        "(() => { const t = document.querySelector('[data-state=md-rules] table'); \
         const a = document.createElement('a'); a.href = '#x'; a.id = 'far'; a.textContent = 'x'; \
         t.querySelector('tbody td').replaceChildren(a); \
         t.scrollLeft = a.getBoundingClientRect().left - t.getBoundingClientRect().left - 8; \
         const head = t.querySelector('tbody th').getBoundingClientRect(); \
         const at = a.getBoundingClientRect(); \
         return at.left >= t.getBoundingClientRect().left && at.right < head.right; })()",
    );
    assert!(under, "the link starts under the sticky column");
    s.focus("#far");
    s.sleep_ms(300);
    let seen: bool = s.eval(
        "(() => { const a = document.getElementById('far').getBoundingClientRect(); \
         const head = document.querySelector('[data-state=md-rules] tbody th').getBoundingClientRect(); \
         return a.left >= head.right - 1; })()",
    );
    assert!(seen, "the focused link is under the sticky column");
    s.assert_clean();
}

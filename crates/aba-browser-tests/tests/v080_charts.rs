//! 0.8.0: the charts' legend colours, the lead colours of a dot pair and the tips of the dot pair,
//! the ranked bars and the heat tiles, in both twins, in headless Chrome under the production CSP:
//! the maud pages `/maud/charts-small` and `/maud/charts-bars` (the script `/aba/aba-chart.js`)
//! and the gallery's `/charts/small` and `/charts/bars` (the Leptos twin, no script). The same
//! ids on both: `dots-lead`, `dots-lower`, `bars-tips`, `heat-tips`, `share`.
//!
//! A legend swatch has its series' colour (light and dark); a lead link is `--ok`, `--danger` or
//! `--border` and dashed with forced colours; a tip shows on hover, stays while the pointer is on
//! it, shows on a tap (a tile that is a link follows its link instead), steps with the keys, goes
//! with Escape and stays inside the viewport with 8 px at both edges of a 320 px screen.

use aba_browser_tests::{Session, View, js_string};
use chromiumoxide::layout::Point;

/// Which twin a page is: the pages of each.
#[derive(Clone, Copy, Debug)]
enum Twin {
    Maud,
    Leptos,
}

const TWINS: [Twin; 2] = [Twin::Maud, Twin::Leptos];

impl Twin {
    fn small(self) -> &'static str {
        match self {
            Twin::Maud => "/maud/charts-small",
            Twin::Leptos => "/charts/small",
        }
    }

    fn bars(self) -> &'static str {
        match self {
            Twin::Maud => "/maud/charts-bars",
            Twin::Leptos => "/charts/bars",
        }
    }
}

/// Opens `path` of `twin` in `view` and waits until the chart `id` is on it.
fn open(s: &mut Session, twin: Twin, path: &str, view: View, id: &str) {
    match twin {
        Twin::Maud => s.open_page(path, view),
        Twin::Leptos => s.open(path, view),
    }
    s.wait_loaded(
        &format!(
            "document.querySelector({}) !== null",
            js_string(&format!("#{id}"))
        ),
        20_000,
    );
}

/// The computed colour of the token `var` (`--ok`), as `rgb(...)`.
fn token(s: &Session, var: &str) -> String {
    s.eval(&format!(
        "(() => {{ const p = document.createElement('span'); p.style.color = 'var({var})'; \
         document.body.appendChild(p); const c = getComputedStyle(p).color; p.remove(); return c; }})()"
    ))
}

/// A computed property of the first element at `selector`.
fn style_of(s: &Session, selector: &str, property: &str) -> String {
    s.eval(&format!(
        "getComputedStyle(document.querySelector({})).getPropertyValue({})",
        js_string(selector),
        js_string(property)
    ))
}

/// The box of the first element at `selector` after scrolling it into the middle of the window:
/// `[left, top, width, height]`.
fn rect(s: &Session, selector: &str) -> [f64; 4] {
    s.eval(&format!(
        "(() => {{ const t = document.querySelector({}); t.scrollIntoView({{ block: 'center' }}); \
         const r = t.getBoundingClientRect(); return [r.left, r.top, r.width, r.height]; }})()",
        js_string(selector)
    ))
}

/// Moves the mouse to the point (`fx`, `fy`) (fractions of the box) of the element at `selector`.
fn hover(s: &Session, selector: &str, fx: f64, fy: f64) {
    let r = rect(s, selector);
    s.block_on(
        s.page()
            .move_mouse(Point::new(r[0] + r[2] * fx, r[1] + r[3] * fy)),
    )
    .unwrap_or_else(|e| panic!("move the mouse over {selector}: {e}"));
}

/// A touch on the element at `selector`: a `pointerdown` of type touch in its middle.
fn tap(s: &Session, selector: &str) {
    let r = rect(s, selector);
    let _: bool = s.eval(&format!(
        "(() => {{ const t = document.querySelector({sel}); \
         t.dispatchEvent(new PointerEvent('pointerdown', {{ pointerType: 'touch', bubbles: true, \
         buttons: 1, clientX: {x}, clientY: {y} }})); return true; }})()",
        sel = js_string(selector),
        x = r[0] + r[2] / 2.0,
        y = r[1] + r[3] / 2.0
    ));
}

/// A touch on the page's body, outside every chart.
fn tap_away(s: &Session) {
    let _: bool = s.eval(
        "(() => { document.body.dispatchEvent(new PointerEvent('pointerdown', \
         { pointerType: 'touch', bubbles: true, buttons: 1, clientX: 1, clientY: 1 })); return true; })()",
    );
}

fn tip_shown(s: &Session, id: &str) -> bool {
    s.eval(&format!(
        "(() => {{ const t = document.querySelector('#{id} .chart-tip'); return !!t && !t.hidden; }})()"
    ))
}

fn wait_shown(s: &Session, id: &str) {
    s.wait_until(
        &format!("(() => {{ const t = document.querySelector('#{id} .chart-tip'); return !!t && !t.hidden && t.children.length > 0; }})()"),
        4_000,
    );
}

fn wait_hidden(s: &Session, id: &str) {
    s.wait_until(
        &format!("document.querySelector('#{id} .chart-tip').hidden"),
        4_000,
    );
}

/// The head text of the shown tip.
fn tip_head(s: &Session, id: &str) -> String {
    s.eval(&format!(
        "(() => {{ const h = document.querySelector('#{id} .chart-tip .chart-tip-head'); \
         return h ? h.textContent.trim() : ''; }})()"
    ))
}

/// The `data-i` of the hit elements marked `on` in the chart `id` (one index, or none).
fn on_index(s: &Session, id: &str) -> Vec<String> {
    s.eval(&format!(
        "[...new Set([...document.querySelectorAll('#{id} [data-i].on')].map(h => h.getAttribute('data-i')))]"
    ))
}

/// The tip's box and the viewport's width: `[left, right, viewport width]`.
fn tip_edges(s: &Session, id: &str) -> [f64; 3] {
    s.eval(&format!(
        "(() => {{ const r = document.querySelector('#{id} .chart-tip').getBoundingClientRect(); \
         return [r.left, r.right, document.documentElement.clientWidth]; }})()"
    ))
}

fn assert_inside(s: &Session, id: &str, what: &str) {
    let [left, right, vw] = tip_edges(s, id);
    assert!(
        left >= 7.0 && right <= vw - 7.0,
        "{what}: the tip ({left}..{right}) keeps 8 px inside the {vw} px viewport"
    );
}

const LIGHT: View = View::new(1280).light().lang("en");
const DARK: View = View::new(1280).dark().lang("en");
const PHONE: View = View::new(320).lang("en");

#[test]
fn a_legend_swatch_has_the_colour_of_its_series_in_light_and_dark() {
    let mut s = Session::new();
    for twin in TWINS {
        for view in [LIGHT, DARK] {
            open(&mut s, twin, twin.small(), view, "dots-lead");
            let (one, two) = (token(&s, "--series-1"), token(&s, "--series-2"));
            assert_ne!(one, two, "{twin:?}: two series colours");
            for (selector, want) in [
                ("#dots-lead .chart-key.s-1 .chart-swatch", &one),
                ("#dots-lead .chart-key.s-2 .chart-swatch", &two),
                ("#share .chart-key.s-1 .chart-swatch", &one),
                ("#share .chart-key.s-2 .chart-swatch", &two),
            ] {
                assert_eq!(
                    &style_of(&s, selector, "color"),
                    want,
                    "{twin:?} {selector}"
                );
                assert_eq!(
                    &style_of(&s, &format!("{selector} :is(circle, rect)"), "fill"),
                    want,
                    "{twin:?} {selector} fill"
                );
            }
            // the name beside it stays the text colour
            assert_eq!(
                style_of(&s, "#dots-lead .chart-key.s-1 .chart-key-name", "color"),
                token(&s, "--text"),
                "{twin:?}: the name keeps the text colour"
            );
            s.assert_clean();
        }
        open(&mut s, twin, twin.bars(), LIGHT, "bars-tips");
        let (one, two) = (token(&s, "--series-1"), token(&s, "--series-2"));
        assert_eq!(
            style_of(&s, "#bars-tips .chart-key.s-1 .chart-swatch", "color"),
            one,
            "{twin:?}: the static key of the ranked bars"
        );
        assert_eq!(
            style_of(&s, "#bars-tips .chart-key.s-2 .chart-swatch", "color"),
            two
        );
    }
}

#[test]
fn a_lead_link_is_ok_danger_or_the_border_and_dashed_with_forced_colours() {
    let mut s = Session::new();
    for twin in TWINS {
        for view in [LIGHT, DARK] {
            open(&mut s, twin, twin.small(), view, "dots-lead");
            let (ok, danger, border) = (
                token(&s, "--ok"),
                token(&s, "--danger"),
                token(&s, "--border"),
            );
            let link = |class: &str| format!("#dots-lead .dot-row.{class} .dot-link");
            assert_eq!(style_of(&s, &link("lead-second"), "stroke"), ok, "{twin:?}");
            assert_eq!(
                style_of(&s, &link("lead-first"), "stroke"),
                danger,
                "{twin:?}"
            );
            assert_eq!(
                style_of(&s, &link("lead-even"), "stroke"),
                border,
                "{twin:?}"
            );
            assert_eq!(
                style_of(
                    &s,
                    "#dots-lead .lead-key.lead-second .chart-swatch line",
                    "stroke"
                ),
                ok,
                "{twin:?}: the key"
            );
            assert_eq!(
                style_of(
                    &s,
                    "#dots-lead .lead-key.lead-first .chart-swatch line",
                    "stroke"
                ),
                danger,
                "{twin:?}: the key"
            );
            // a row without two values has no lead class
            assert_eq!(
                s.count("#dots-lead .dot-row:not([class*='lead-'])"),
                1,
                "{twin:?}"
            );
        }
        // forced colours: the first-ahead link is dashed, never colour alone
        open(&mut s, twin, twin.small(), LIGHT, "dots-lead");
        s.forced_colors(true);
        let dash = |class: &str| {
            style_of(
                &s,
                &format!("#dots-lead .dot-row.{class} .dot-link"),
                "stroke-dasharray",
            )
        };
        assert_ne!(
            dash("lead-first"),
            "none",
            "{twin:?}: dashed with forced colours"
        );
        assert_eq!(dash("lead-second"), "none", "{twin:?}: solid");
        s.forced_colors(false);
    }
}

#[test]
fn hovering_a_dot_row_shows_its_tip_and_it_stays_while_the_pointer_is_on_it() {
    let mut s = Session::new();
    for twin in TWINS {
        open(&mut s, twin, twin.small(), LIGHT, "dots-lead");
        assert!(
            !tip_shown(&s, "dots-lead"),
            "{twin:?}: none before the pointer comes"
        );
        hover(&s, "#dots-lead .dot-row[data-i='0']", 0.5, 0.5);
        wait_shown(&s, "dots-lead");
        assert_eq!(tip_head(&s, "dots-lead"), "Item 1", "{twin:?}");
        assert_eq!(on_index(&s, "dots-lead"), vec!["0"], "{twin:?}");
        let rows: Vec<String> = s.eval(
            "[...document.querySelectorAll('#dots-lead .chart-tip .chart-tip-row')].map(r => r.textContent.replace(/\\s+/g, ' ').trim())",
        );
        assert_eq!(rows.len(), 3, "{twin:?}: two values and the lead: {rows:?}");
        assert!(
            rows[0].starts_with("Team A") && rows[1].starts_with("Team B"),
            "{rows:?}"
        );
        assert!(rows[2].starts_with("Team B ahead"), "{twin:?}: {rows:?}");
        assert_inside(&s, "dots-lead", &format!("{twin:?} hover"));
        // the tip is placed through custom properties, never a style attribute
        let placed: String = s.eval(
            "document.querySelector('#dots-lead .chart-tip').style.getPropertyValue('--tip-x')",
        );
        assert!(placed.ends_with("px"), "{twin:?}: --tip-x {placed:?}");
        // the pointer moves onto the tip: it stays
        hover(&s, "#dots-lead .chart-tip", 0.5, 0.5);
        s.sleep_ms(300);
        assert!(
            tip_shown(&s, "dots-lead"),
            "{twin:?}: stays while the pointer is on it"
        );
        // another row: another tip
        hover(&s, "#dots-lead .dot-row[data-i='2']", 0.9, 0.5);
        s.wait_until(
            "document.querySelector('#dots-lead .chart-tip .chart-tip-head').textContent.trim() === 'Item 3'",
            4_000,
        );
        let rows: Vec<String> = s.eval(
            "[...document.querySelectorAll('#dots-lead .chart-tip .chart-tip-row')].map(r => r.textContent.replace(/\\s+/g, ' ').trim())",
        );
        assert_eq!(
            rows.last().map(String::as_str),
            Some("even"),
            "{twin:?}: {rows:?}"
        );
        // away from the chart it goes
        s.block_on(s.page().move_mouse(Point::new(2.0, 2.0)))
            .expect("move away");
        wait_hidden(&s, "dots-lead");
        assert!(
            on_index(&s, "dots-lead").is_empty(),
            "{twin:?}: no row stays marked"
        );
        s.assert_clean();
    }
}

#[test]
fn a_row_with_the_apps_markup_shows_it_below_a_rule() {
    let mut s = Session::new();
    for twin in TWINS {
        open(&mut s, twin, twin.small(), LIGHT, "dots-lead");
        hover(&s, "#dots-lead .dot-row[data-i='4']", 0.5, 0.5);
        wait_shown(&s, "dots-lead");
        assert_eq!(
            s.text("#dots-lead .chart-tip .chart-tip-extra")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" "),
            "Seen in 3 places",
            "{twin:?}"
        );
        assert_ne!(
            style_of(
                &s,
                "#dots-lead .chart-tip .chart-tip-extra",
                "border-top-width"
            ),
            "0px",
            "{twin:?}: a rule above the extra"
        );
        open(&mut s, twin, twin.bars(), LIGHT, "bars-tips");
        hover(&s, "#bars-tips .chart-name[data-i='0']", 0.3, 0.5);
        wait_shown(&s, "bars-tips");
        assert_eq!(tip_head(&s, "bars-tips"), "Alpha", "{twin:?}");
        assert!(
            s.exists("#bars-tips .chart-tip .chart-tip-extra"),
            "{twin:?}: alpha has an extra"
        );
        // the bar and the name of the row are both marked
        assert!(
            s.count("#bars-tips [data-i='0'].on") >= 2,
            "{twin:?}: the name and the bar"
        );
        // the row without a value has a head and no value row; one without an extra has none
        hover(&s, "#bars-tips .chart-name[data-i='3']", 0.3, 0.5);
        s.wait_until(
            "document.querySelector('#bars-tips .chart-tip .chart-tip-head').textContent.trim() === 'Delta'",
            4_000,
        );
        assert!(
            !s.exists("#bars-tips .chart-tip .chart-tip-row"),
            "{twin:?}: nothing to read"
        );
        assert!(
            !s.exists("#bars-tips .chart-tip .chart-tip-extra"),
            "{twin:?}: no extra"
        );
        s.assert_clean();
    }
}

#[test]
fn a_tap_shows_a_tip_a_tap_elsewhere_puts_it_away_and_a_link_tile_is_followed() {
    let mut s = Session::new();
    for twin in TWINS {
        open(&mut s, twin, twin.small(), PHONE, "dots-lead");
        tap(&s, "#dots-lead .dot-row[data-i='1']");
        wait_shown(&s, "dots-lead");
        assert_eq!(tip_head(&s, "dots-lead"), "Item 2", "{twin:?}");
        assert_inside(&s, "dots-lead", &format!("{twin:?} tap"));
        // a tap on the tip itself keeps it
        tap(&s, "#dots-lead .chart-tip");
        s.sleep_ms(200);
        assert!(
            tip_shown(&s, "dots-lead"),
            "{twin:?}: a tap on the tip keeps it"
        );
        tap_away(&s);
        wait_hidden(&s, "dots-lead");
        // heat tiles: item 2 has a tip and no link; item 1 is a link and its tap is the link's
        tap(&s, "#heat-tips .heat-tile[data-i='1']");
        wait_shown(&s, "heat-tips");
        assert_eq!(tip_head(&s, "heat-tips"), "Item 2", "{twin:?}");
        tap_away(&s);
        wait_hidden(&s, "heat-tips");
        tap(&s, "#heat-tips .heat-tile[data-i='0']");
        s.sleep_ms(300);
        assert!(
            !tip_shown(&s, "heat-tips"),
            "{twin:?}: a tap on a link tile shows no tip"
        );
        // a tile without a tip does not answer at all
        tap(&s, "#heat-tips .heat-tile:not([data-i])");
        s.sleep_ms(200);
        assert!(!tip_shown(&s, "heat-tips"), "{twin:?}");
        s.assert_clean();
        s.assert_no_overflow();
    }
}

#[test]
fn the_keys_step_through_the_rows_and_escape_puts_the_tip_away() {
    let mut s = Session::new();
    for twin in TWINS {
        open(&mut s, twin, twin.small(), LIGHT, "dots-lead");
        rect(&s, "#dots-lead");
        s.focus("#dots-lead");
        s.press("ArrowDown");
        wait_shown(&s, "dots-lead");
        assert_eq!(tip_head(&s, "dots-lead"), "Item 1", "{twin:?}");
        assert_eq!(on_index(&s, "dots-lead"), vec!["0"], "{twin:?}");
        s.press("ArrowDown");
        s.wait_until(
            "document.querySelector('#dots-lead .chart-tip .chart-tip-head').textContent.trim() === 'Item 2'",
            4_000,
        );
        let live = s.text("#dots-lead .chart-live");
        assert!(
            live.contains("Item 2") && live.contains("Team A"),
            "{twin:?}: live region {live:?}"
        );
        s.press("End");
        s.wait_until(
            "document.querySelector('#dots-lead .chart-tip .chart-tip-head').textContent.trim() === 'Item 5'",
            4_000,
        );
        assert!(
            s.text("#dots-lead .chart-live")
                .contains("Seen in 3 places"),
            "{twin:?}"
        );
        s.press("ArrowDown");
        assert_eq!(
            tip_head(&s, "dots-lead"),
            "Item 5",
            "{twin:?}: stops at the end"
        );
        s.press("Home");
        s.wait_until(
            "document.querySelector('#dots-lead .chart-tip .chart-tip-head').textContent.trim() === 'Item 1'",
            4_000,
        );
        s.press("ArrowUp");
        assert_eq!(
            tip_head(&s, "dots-lead"),
            "Item 1",
            "{twin:?}: stops at the start"
        );
        s.press("Escape");
        wait_hidden(&s, "dots-lead");
        assert!(on_index(&s, "dots-lead").is_empty(), "{twin:?}");
        assert_eq!(
            s.text("#dots-lead .chart-live").trim(),
            "",
            "{twin:?}: the live region clears"
        );

        // the ranked bars
        open(&mut s, twin, twin.bars(), LIGHT, "bars-tips");
        rect(&s, "#bars-tips");
        s.focus("#bars-tips");
        s.press("ArrowUp");
        wait_shown(&s, "bars-tips");
        assert_eq!(
            tip_head(&s, "bars-tips"),
            "Epsilon",
            "{twin:?}: Up starts at the last row"
        );
        s.press("Home");
        s.wait_until(
            "document.querySelector('#bars-tips .chart-tip .chart-tip-head').textContent.trim() === 'Alpha'",
            4_000,
        );
        s.press("Escape");
        wait_hidden(&s, "bars-tips");

        // the heat tiles step sideways too and skip the tile without a tip
        open(&mut s, twin, twin.small(), LIGHT, "heat-tips");
        rect(&s, "#heat-tips");
        s.focus("#heat-tips");
        for want in ["Item 1", "Item 2", "Item 4", "Item 5"] {
            s.press("ArrowRight");
            s.wait_until(
                &format!(
                    "(() => {{ const h = document.querySelector('#heat-tips .chart-tip .chart-tip-head'); return !!h && h.textContent.trim() === {}; }})()",
                    js_string(want)
                ),
                4_000,
            );
        }
        s.press("ArrowLeft");
        s.wait_until(
            "document.querySelector('#heat-tips .chart-tip .chart-tip-head').textContent.trim() === 'Item 4'",
            4_000,
        );
        s.press("Escape");
        wait_hidden(&s, "heat-tips");
        s.assert_clean();
    }
}

#[test]
fn a_tile_that_is_a_link_shows_its_tip_while_it_has_the_focus() {
    let mut s = Session::new();
    for twin in TWINS {
        open(&mut s, twin, twin.small(), LIGHT, "heat-tips");
        rect(&s, "#heat-tips");
        s.focus("#heat-tips .heat-tile[data-i='0'] a");
        wait_shown(&s, "heat-tips");
        assert_eq!(tip_head(&s, "heat-tips"), "Item 1", "{twin:?}");
        assert!(
            s.text("#heat-tips .chart-tip")
                .contains("Item 1, a made-up name"),
            "{twin:?}"
        );
        s.press("Escape");
        wait_hidden(&s, "heat-tips");
        // the focus leaves the tiles: nothing stays
        let _: bool = s.eval("(() => { document.activeElement.blur(); return true; })()");
        s.focus("#heat-tips .heat-tile[data-i='0'] a");
        wait_shown(&s, "heat-tips");
        s.press("Tab");
        s.press("Tab");
        s.wait_until(
            "!document.querySelector('#heat-tips').contains(document.activeElement)",
            4_000,
        );
        wait_hidden(&s, "heat-tips");
        assert!(on_index(&s, "heat-tips").is_empty(), "{twin:?}");
    }
}

#[test]
fn a_tip_stays_inside_a_320_px_screen_at_both_edges() {
    let mut s = Session::new();
    for twin in TWINS {
        open(&mut s, twin, twin.small(), PHONE, "dots-lead");
        for (fx, side) in [(0.02, "left"), (0.98, "right")] {
            for row in [0, 4] {
                hover(&s, &format!("#dots-lead .dot-row[data-i='{row}']"), fx, 0.5);
                wait_shown(&s, "dots-lead");
                assert_inside(&s, "dots-lead", &format!("{twin:?} dots row {row} {side}"));
            }
        }
        for tile in [0, 1, 3, 4] {
            for fx in [0.05, 0.95] {
                hover(
                    &s,
                    &format!("#heat-tips .heat-tile[data-i='{tile}']"),
                    fx,
                    0.5,
                );
                wait_shown(&s, "heat-tips");
                assert_inside(&s, "heat-tips", &format!("{twin:?} tile {tile} at {fx}"));
            }
        }
        // by key the tip centres on the row and is still held inside
        s.block_on(s.page().move_mouse(Point::new(2.0, 2.0)))
            .expect("move away");
        rect(&s, "#dots-lead");
        s.focus("#dots-lead");
        for key in ["ArrowDown", "End", "Home"] {
            s.press(key);
            wait_shown(&s, "dots-lead");
            assert_inside(&s, "dots-lead", &format!("{twin:?} key {key}"));
        }
        s.assert_clean();
        s.assert_no_overflow();

        open(&mut s, twin, twin.bars(), PHONE, "bars-tips");
        for fx in [0.05, 0.95] {
            hover(&s, "#bars-tips .chart-name[data-i='0']", fx, 0.5);
            wait_shown(&s, "bars-tips");
            assert_inside(&s, "bars-tips", &format!("{twin:?} bars at {fx}"));
        }
        s.assert_clean();
        s.assert_no_overflow();
    }
}

#[test]
fn a_tip_flips_below_a_row_at_the_top_of_the_screen() {
    let mut s = Session::new();
    for twin in TWINS {
        open(&mut s, twin, twin.small(), LIGHT, "dots-lead");
        // the row at the very top of the window: no room above it
        let _: bool = s.eval(
            "(() => { const r = document.querySelector('#dots-lead .dot-row[data-i=\"0\"]'); \
             window.scrollBy(0, r.getBoundingClientRect().top - 2); return true; })()",
        );
        let r: Vec<f64> = s.eval(
            "(() => { const r = document.querySelector('#dots-lead .dot-row[data-i=\"0\"]').getBoundingClientRect(); \
             return [r.left + r.width / 2, r.top + r.height / 2]; })()",
        );
        s.block_on(s.page().move_mouse(Point::new(r[0], r[1])))
            .expect("move the mouse");
        wait_shown(&s, "dots-lead");
        let below: bool = s.eval(
            "(() => { const t = document.querySelector('#dots-lead .chart-tip').getBoundingClientRect(); \
             const r = document.querySelector('#dots-lead .dot-row[data-i=\"0\"]').getBoundingClientRect(); \
             return t.top >= r.bottom - 1; })()",
        );
        assert!(below, "{twin:?}: below the row");
    }
}

/// A client-side move to `path` (no page load), and the wait for its first chart.
fn route(s: &Session, path: &str, want: &str) {
    let _: bool = s.eval(&format!(
        "(() => {{ history.pushState({{}}, '', {}); window.dispatchEvent(new PopStateEvent('popstate')); return true; }})()",
        js_string(path)
    ));
    s.wait_until(
        &format!("document.querySelector({}) !== null", js_string(want)),
        10_000,
    );
}

#[test]
fn a_chart_that_goes_takes_its_window_listener_with_it() {
    let mut s = Session::new();
    s.open("/charts/line", LIGHT);
    s.wait_loaded("document.querySelector('.chart') !== null", 20_000);
    let loads = s.loads();
    // count the window's pointerdown listeners that are added and removed from here on
    let _: bool = s.eval(
        "(() => { window.__down = { added: 0, removed: 0 }; \
         const add = window.addEventListener.bind(window), del = window.removeEventListener.bind(window); \
         window.addEventListener = (t, ...a) => { if (t === 'pointerdown') window.__down.added++; return add(t, ...a); }; \
         window.removeEventListener = (t, ...a) => { if (t === 'pointerdown') window.__down.removed++; return del(t, ...a); }; \
         return true; })()",
    );
    for _ in 0..5 {
        route(&s, "/charts/small", "#dots-lead");
        route(&s, "/charts/line", ".chart");
    }
    let (added, removed): (i64, i64) = s.eval("[window.__down.added, window.__down.removed]");
    assert_eq!(s.loads(), loads, "the moves were page loads");
    assert!(
        added >= 5,
        "the small charts page has tips: a listener per visit, saw {added}"
    );
    assert_eq!(
        added, removed,
        "every pointerdown listener of a chart goes with the chart ({added} added, {removed} removed)"
    );
}

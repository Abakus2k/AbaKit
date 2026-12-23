//! 0.12.0: the readout that is pressed as a whole, and the one that keeps the room of words and
//! units, in headless Chrome under the production CSP. The Leptos pages are `/data/readout-press`
//! and `/data/readout-words`, the maud twins stand on `/maud/v0120-press`.

use aba_browser_tests::{Session, View, js_string};

const PRESS: &str = "/data/readout-press";
const WORDS: &str = "/data/readout-words";
const MAUD: &str = "/maud/v0120-press";
const EN: View = View::phone().lang("en");
const SMALL: View = View::small_phone().lang("en");
const WIDE: View = View::desktop().lang("en");
const SIZES: [&str; 4] = ["normal", "big", "fill", "compact"];

fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

fn legible(s: &Session, on: bool) {
    let _: bool = s.eval(&format!(
        "(document.documentElement.classList.toggle('legible', {on}), true)"
    ));
}

/// Watches `selector` for `ms`: the place, the size and the type's size of every match at every
/// frame. How many different layouts there were, and how often a live region changed.
fn watch(s: &Session, selector: &str, ms: u64) -> (usize, u32) {
    let _: bool = s.eval(&format!(
        "(() => {{ const w = window.__watch = {{ seen: new Set(), said: 0, on: true }}; \
         const read = () => {{ if (!w.on) return; \
           w.seen.add(JSON.stringify([...document.querySelectorAll({})].map(e => {{ \
             const r = e.getBoundingClientRect(); \
             return [...[r.left, r.top, r.width, r.height].map(n => Math.round(n * 10)), \
               getComputedStyle(e).fontSize]; }}))); \
           requestAnimationFrame(read); }}; \
         document.querySelectorAll('[role=status], [aria-live]').forEach(n => \
           new MutationObserver(m => {{ w.said += m.length; }}).observe(n, {{ childList: true, characterData: true, subtree: true }})); \
         read(); return true; }})()",
        js_string(selector)
    ));
    s.sleep_ms(ms);
    s.eval("(() => { const w = window.__watch; w.on = false; return [w.seen.size, w.said]; })()")
}

/// Counts from now on how often the name of `button` is written.
fn count_names(s: &Session, button: &str) {
    let _: bool = s.eval(&format!(
        "(() => {{ window.__names = 0; new MutationObserver(m => {{ window.__names += m.length; }})\
         .observe(document.querySelector({}), {{ attributes: true, attributeFilter: ['aria-label'] }}); \
         return true; }})()",
        js_string(button)
    ));
}

fn names(s: &Session) -> u32 {
    s.eval("window.__names")
}

fn pressed(s: &Session) -> u32 {
    s.text("#pressed").trim().parse().expect("a count")
}

fn blur(s: &Session) {
    let _: bool = s.eval("(document.activeElement.blur(), true)");
}

/// Whether the name of the button at `selector` says the number that is shown at this moment.
fn is_current(selector: &str) -> String {
    format!(
        "(() => {{ const b = document.querySelector({}); \
         return b.getAttribute('aria-label').includes(', ' + b.querySelector('.live-digits').textContent + ' m'); }})()",
        js_string(selector)
    )
}

// ---- the pages --------------------------------------------------------------------------------

#[test]
fn the_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page(PRESS);
    s.check_page(WORDS);
    for view in View::all() {
        s.open_page(MAUD, view);
        s.assert_clean();
        s.assert_no_overflow();
        s.screenshot(&format!("maud-press-{}", view.slug()));
    }
    for view in [SMALL, WIDE] {
        for (page, name) in [(PRESS, "press"), (WORDS, "words")] {
            s.open(page, view);
            legible(&s, true);
            s.assert_no_overflow();
            s.screenshot(&format!("{name}-legible-{}", view.slug()));
        }
    }
}

// ---- the name ---------------------------------------------------------------------------------

#[test]
fn ten_values_a_second_in_a_focused_readout_move_nothing_and_say_nothing() {
    let mut s = Session::new();
    let button = at("press-live", ".readout-press");
    let all = format!(
        "{}, {}, {}, {}",
        at("press-live", ".readout"),
        at("press-live", ".live-number"),
        at("press-live", ".live-unit"),
        at("press-live", ".btn")
    );
    for view in [SMALL, WIDE] {
        s.open(PRESS, view);
        s.focus(&button);
        let name = s.attr(&button, "aria-label").expect("a name");
        count_names(&s, &button);
        let ticks: u32 = s.eval("+document.querySelector('[data-ticks]').dataset.ticks");
        let (layouts, said) = watch(&s, &all, 3000);
        let after: u32 = s.eval("+document.querySelector('[data-ticks]').dataset.ticks");
        assert!(after > ticks + 15, "the feed ran: {ticks} to {after}");
        assert_eq!((layouts, said), (1, 0), "at {}", view.width);
        assert_eq!(names(&s), 0, "the name of a focused button changed");
        assert_eq!(s.attr(&button, "aria-label"), Some(name.clone()));
        // The focus goes: the name is current at once.
        let current: String = s.eval(&format!(
            "(() => {{ const b = document.querySelector({}); b.blur(); window.__after = null; \
             setTimeout(() => {{ window.__after = {}; }}, 0); return ''; }})()",
            js_string(&button),
            is_current(&button)
        ));
        assert_eq!(current, "");
        s.wait_until("window.__after === true", 2000);
        assert_ne!(s.attr(&button, "aria-label"), Some(name));
        s.assert_clean();
    }
}

#[test]
fn the_name_follows_the_value_every_two_seconds_and_is_current_as_the_focus_comes() {
    let mut s = Session::new();
    s.open(PRESS, EN);
    let button = at("press-live", ".readout-press");
    count_names(&s, &button);
    s.sleep_ms(5000);
    let times = names(&s);
    assert!((2..=4).contains(&times), "{times} names in 5 s");
    // The name is behind the value; then the focus comes.
    s.wait_until(&format!("!{}", is_current(&button)), 3000);
    let _: bool = s.eval(&format!(
        "(() => {{ const b = document.querySelector({}); window.__first = null; \
         b.addEventListener('focus', () => queueMicrotask(() => {{ window.__first = {}; }})); \
         b.focus(); return true; }})()",
        js_string(&button),
        is_current(&button)
    ));
    s.wait_until("window.__first !== null", 2000);
    assert!(
        s.eval::<bool>("window.__first"),
        "the first reading is an old value"
    );
    let node = s.ax_of(&button);
    assert_eq!(Some(node.name), s.attr(&button, "aria-label"));
    // Another label goes through at once, with the focus on the button.
    let frozen = s.attr(&button, "aria-label");
    let _: bool = s.eval("(document.querySelector('#rename').click(), true)");
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('aria-label').startsWith('Height, ')",
            js_string(&button)
        ),
        1000,
    );
    assert_ne!(s.attr(&button, "aria-label"), frozen);
    s.assert_clean();
}

#[test]
fn a_pressable_readout_is_one_button_and_a_press_runs_once() {
    let mut s = Session::new();
    s.open(PRESS, EN);
    let button = at("press-dialog", ".readout-press");
    let node = s.ax_of(&button);
    assert_eq!(
        (node.role.as_str(), node.name.as_str()),
        ("button", "Normal, 12.5 m/s")
    );
    let named: Vec<String> = s
        .ax_tree()
        .into_iter()
        .filter(|n| n.role == "button")
        .map(|n| n.name)
        .filter(|n| n.contains("12.5 m/s"))
        .collect();
    assert_eq!(
        named,
        [
            "Normal, 12.5 m/s",
            "Caution, 12.5 m/s, Caution",
            "Warning, 12.5 m/s, Warning",
            "Stale, 12.5 m/s, Stale"
        ]
    );
    // No group around it, and no second stop inside: Tab leaves it.
    assert!(!s.exists(&at("press-dialog", ".readout[role]")));
    let inside: usize = s.count(&at(
        "press-live",
        ".readout-press :is(a, button, [tabindex])",
    ));
    assert_eq!(inside, 0);
    let live = at("press-live", ".readout-press");
    s.focus(&live);
    s.press("Tab");
    assert_eq!(s.focused().id, "to-normal");
    // Each way to press it runs the callback once.
    s.focus(&live);
    for (n, key) in ["Enter", " "].into_iter().enumerate() {
        s.press(key);
        s.wait_until(
            &format!(
                "+document.querySelector('#pressed').textContent === {}",
                n + 1
            ),
            2000,
        );
    }
    s.touch_click(&live);
    s.click(&live);
    s.sleep_ms(200);
    assert_eq!(pressed(&s), 4);
    // It opens a sheet, and the focus comes back to it.
    s.focus(&button);
    s.press("Enter");
    s.wait_for("dialog[open]", 3000);
    s.press("Escape");
    s.wait_until("!document.querySelector('dialog[open]')", 3000);
    s.wait_until(
        &format!(
            "document.activeElement === document.querySelector({})",
            js_string(&button)
        ),
        2000,
    );
    s.assert_clean();
}

#[test]
fn a_state_that_lasts_is_said_once_beside_the_button_and_not_by_its_name() {
    let mut s = Session::new();
    s.open(PRESS, EN);
    let region = at("press-live", ".readout.pressable > [role=status]");
    let button = at("press-live", ".readout-press");
    assert!(s.exists(&region));
    assert!(!s.exists(&at("press-live", ".readout-press [role=status]")));
    assert_eq!(s.text(&region), "");
    s.focus(&button);
    count_names(&s, &button);
    let block = at(
        "press-live",
        ".readout, [data-state='press-live'] .live-number",
    );
    // The state comes while the watch runs.
    let _: bool =
        s.eval("(setTimeout(() => document.querySelector('#to-caution').click(), 400), true)");
    let (layouts, said) = watch(&s, &block, 2500);
    assert_eq!(said, 1, "said once");
    assert_eq!(layouts, 1, "the state moved the readout");
    assert_eq!(s.text(&region), "Altitude: Caution");
    assert_eq!(names(&s), 0, "the name of the focused button changed");
    blur(&s);
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('aria-label').endsWith(', Caution')",
            js_string(&button)
        ),
        1000,
    );
    s.assert_clean();
}

// ---- the link ---------------------------------------------------------------------------------

#[test]
fn a_changing_address_keeps_the_link_and_its_focus() {
    let mut s = Session::new();
    s.open(PRESS, EN);
    let link = at("press-link", "a.readout-press");
    let node = s.ax_of(&at("press-link", ".readout:nth-child(2) .readout-press"));
    assert_eq!(
        (node.role.as_str(), node.name.as_str()),
        ("link", "Mode, Standby")
    );
    s.focus(&link);
    let _: bool = s.eval(&format!(
        "(window.__link = document.querySelector({}), document.querySelector('#address').click(), true)",
        js_string(&link)
    ));
    s.wait_until("window.__link.getAttribute('href') === '#two'", 2000);
    assert!(s.eval::<bool>("document.activeElement === window.__link"));
    // The callback runs with the link.
    let mode = at("press-link", ".readout:nth-child(2) .readout-press");
    s.click(&mode);
    s.wait_until("location.hash === '#mode'", 2000);
    assert_eq!(pressed(&s), 1);
    // Without an address and without a callback it is a plain readout again.
    let _: bool = s.eval("(document.querySelector('#no-address').click(), true)");
    s.wait_for(
        &at("press-link", ".readout:not(.pressable)[role=group]"),
        2000,
    );
    s.assert_clean();
}

// ---- the look ---------------------------------------------------------------------------------

/// The boxes of a readout and of its parts, from its own corner, with the type's size.
const PARTS: &str = "(() => { const parts = r => { const o = r.getBoundingClientRect(); \
    return [r, ...r.querySelectorAll('.live-label, .live-note, .live-value, .live-number, .live-digits, .live-unit, .live-trend, .live-range, .live-state, .live-state .icon')] \
      .map(e => { const b = e.getBoundingClientRect(); \
        return [e === r ? 'readout' : e.getAttribute('class'), ...[b.left - o.left, b.top - o.top, b.width, b.height].map(n => Math.round(n * 10) / 10), getComputedStyle(e).fontSize].join(' '); }); }; \
    const all = [...document.querySelectorAll(SELECTOR)]; \
    const off = []; \
    for (let i = 0; i < all.length; i += 2) { \
      if (all[i].matches('.pressable') || !all[i + 1].matches('.pressable')) off.push('no pair'); \
      const [a, b] = [parts(all[i]), parts(all[i + 1])]; \
      a.forEach((line, n) => { if (line.replace(' pressable', '') !== b[n]) off.push(line + ' | ' + b[n]); }); } \
    return [all.length, off]; })()";

#[test]
fn a_pressable_readout_and_a_plain_one_are_the_same_to_the_pixel() {
    let mut s = Session::new();
    for (page, view) in [(PRESS, SMALL), (PRESS, WIDE), (MAUD, SMALL), (MAUD, WIDE)] {
        s.open_page(page, view);
        if page == MAUD {
            // A row of a grid stretches both of a pair to one height: not here, so a pressable one
            // that is higher shows.
            let _: bool = s.eval(
                "(() => { const css = new CSSStyleSheet(); css.replaceSync('.readouts { align-items: start; }'); \
                 document.adoptedStyleSheets = [...document.adoptedStyleSheets, css]; return true; })()",
            );
        }
        s.wait_for(&at("press-pairs-fill", ".readout-press"), 9000);
        for look in ["plain", "legible", "forced"] {
            legible(&s, look == "legible");
            s.forced_colors(look == "forced");
            for size in SIZES {
                let selector = at(&format!("press-pairs-{size}"), ".readout");
                let (count, off): (usize, Vec<String>) =
                    s.eval(&PARTS.replace("SELECTOR", &js_string(&selector)));
                assert_eq!(count, 8, "{page} {size}");
                assert!(
                    off.is_empty(),
                    "{page} {} {look} {size}: {off:#?}",
                    view.width
                );
            }
        }
        s.forced_colors(false);
    }
}

#[test]
fn a_compact_one_is_44_px_high_and_its_edge_is_the_button() {
    let mut s = Session::new();
    for look in ["plain", "legible", "forced"] {
        s.open(PRESS, SMALL);
        legible(&s, look == "legible");
        s.forced_colors(look == "forced");
        let places: Vec<(f64, bool)> = s.eval(
            "[...document.querySelectorAll('.readout.pressable')].map(r => { \
               r.scrollIntoView({ block: 'center' }); \
               const b = r.getBoundingClientRect(), p = r.querySelector('.readout-press'); \
               const [x, y] = [(b.left + b.right) / 2, (b.top + b.bottom) / 2]; \
               const hit = [[x, b.top + 0.5], [x, b.bottom - 0.5], [b.left + 0.5, y], [b.right - 0.5, y], [x, y]] \
                 .every(([x, y]) => document.elementFromPoint(x, y) === p); \
               return [b.height, hit]; })",
        );
        assert!(places.len() > 20, "{}", places.len());
        for (height, hit) in places {
            assert!(height >= 44.0, "{height}");
            assert!(hit, "the edge is no button ({look})");
        }
        // A compact one is no higher than the 44 px need.
        let strip: f64 = s.eval(&format!(
            "document.querySelector({}).getBoundingClientRect().height",
            js_string(&at("press-dialog", ".readout"))
        ));
        assert!(look == "legible" || strip < 45.5, "{strip}");
    }
}

#[test]
fn the_focus_ring_stands_around_every_state_and_moves_nothing() {
    let mut s = Session::new();
    for page in [PRESS, MAUD] {
        for look in ["plain", "legible", "forced"] {
            s.open_page(page, EN);
            s.wait_for(&at("press-pairs-normal", ".readout-press"), 9000);
            legible(&s, look == "legible");
            s.forced_colors(look == "forced");
            for size in SIZES {
                // Each ring over the four states, the keyboard's way to focus.
                let boxes = "(() => JSON.stringify([...document.querySelectorAll('.readout, .live-number, .live-state')].map(e => { const b = e.getBoundingClientRect(); return [b.left, b.top + scrollY, b.width, b.height].map(Math.round); })))()";
                for nth in [2, 4, 6, 8] {
                    // In the gallery each pair has a grid of its own, on the server's page all are in one.
                    let picked = format!(
                        "[...document.querySelectorAll({})][{}]",
                        js_string(&at(&format!("press-pairs-{size}"), ".readout")),
                        nth - 1
                    );
                    let plain =
                        picked.replace(&format!("[{}]", nth - 1), &format!("[{}]", nth - 2));
                    let before: String = s.eval(boxes);
                    let ring: Vec<String> = s.eval(&format!(
                        "(() => {{ const r = {picked}; r.querySelector('.readout-press').focus({{ focusVisible: true }}); \
                         const c = getComputedStyle(r), q = getComputedStyle({plain}), p = getComputedStyle(r.querySelector('.readout-press')); \
                         const probe = document.createElement('i'); probe.style.color = {}; document.body.append(probe); \
                         const focus = getComputedStyle(probe).color; probe.remove(); \
                         return [c.outlineStyle, c.outlineWidth, c.outlineOffset, String(c.outlineColor === focus), p.outlineStyle, \
                           String(c.borderTopWidth === q.borderTopWidth && c.borderTopStyle === q.borderTopStyle && c.borderTopColor === q.borderTopColor)]; }})()",
                        if look == "forced" { "'Highlight'" } else { "'var(--focus)'" }
                    ));
                    let after: String = s.eval(boxes);
                    let place = format!("{page} {look} {size} {nth}");
                    assert_eq!(
                        ring,
                        ["solid", "3px", "2px", "true", "none", "true"],
                        "{place}"
                    );
                    assert_eq!(before, after, "{place}");
                }
            }
            s.screenshot(&format!("ring-{}-{look}", page.replace('/', "-")));
            s.forced_colors(false);
        }
    }
}

#[test]
fn the_pointer_shows_on_every_state_without_a_new_size() {
    let mut s = Session::new();
    s.open(PRESS, WIDE);
    let look = |s: &Session, pair: usize| -> Vec<String> {
        s.eval(&format!(
            "(() => {{ const r = [...document.querySelectorAll('[data-state=press-pairs-normal] .pressable')][{pair}]; \
             const c = getComputedStyle(r), b = r.getBoundingClientRect(); \
             return [c.backgroundColor, c.boxShadow, `${{b.width}} ${{b.height}}`]; }})()"
        ))
    };
    for (n, state) in ["normal", "caution", "warning", "stale"]
        .into_iter()
        .enumerate()
    {
        s.move_mouse(1.0, 1.0);
        let before = look(&s, n);
        assert_eq!(before[1], "none", "{state}");
        s.hover(&format!(
            "[data-state=press-pairs-normal] [data-pair]:nth-of-type({}) .pressable",
            n + 1
        ));
        let over = look(&s, n);
        assert_eq!(before[2], over[2], "{state} has a new size");
        if n == 1 || n == 2 {
            assert_eq!(before[0], over[0], "{state} keeps its ground");
            assert!(over[1].contains("inset"), "{state}: {over:?}");
        } else {
            assert_ne!(before[0], over[0], "{state} shows the pointer");
        }
    }
    s.assert_clean();
}

#[test]
fn a_state_that_comes_moves_nothing_in_any_size_or_look() {
    let mut s = Session::new();
    // The same readout, plain and pressable, once in each state.
    let heights = "(() => [...document.querySelectorAll(SELECTOR)].map(r => { const o = r.getBoundingClientRect(), n = r.querySelector('.live-number').getBoundingClientRect(); \
        return [o.height, n.left - o.left, n.top - o.top].map(v => Math.round(v * 10) / 10).join(' '); }))()";
    for view in [SMALL, WIDE] {
        s.open(PRESS, view);
        for look in ["plain", "legible", "forced"] {
            legible(&s, look == "legible");
            s.forced_colors(look == "forced");
            for size in SIZES {
                let selector = at(&format!("press-pairs-{size}"), ".readout");
                let mut all: Vec<String> =
                    s.eval(&heights.replace("SELECTOR", &js_string(&selector)));
                assert_eq!(all.len(), 8);
                all.dedup();
                assert_eq!(all.len(), 1, "{size}, {look}, {}: {all:?}", view.width);
            }
        }
    }
}

// ---- room for words and units -----------------------------------------------------------------

#[test]
fn words_numbers_and_a_missing_unit_share_one_layout() {
    let mut s = Session::new();
    for view in [SMALL, WIDE] {
        for on in [false, true] {
            s.open(WORDS, view);
            legible(&s, on);
            let each = |rest: &str| {
                SIZES
                    .map(|size| at(&format!("words-{size}"), rest))
                    .join(", ")
            };
            let all = [
                each(".readout"),
                each(".live-value"),
                each(".live-number"),
                each(".live-digits"),
                each(".live-unit"),
                each(".btn"),
                each("[data-below]"),
            ]
            .join(", ");
            let place = format!("{}, legible {on}", view.width);
            assert_eq!(s.count(&each(".live-unit")), 12, "{place}");
            // Two rounds of everything that can stand there.
            let (layouts, _) = watch(&s, &all, 1800);
            assert_eq!(layouts, 1, "{place}");
            // The proof that this sees it: the same contents without the room move.
            let bare = format!(
                "{}, {}, {}",
                at("words-not-kept", ".readout"),
                at("words-not-kept", ".live-number"),
                at("words-not-kept", ".btn")
            );
            let (layouts, _) = watch(&s, &bare, 900);
            assert!(layouts > 1, "{place}: nothing moved without the room");
            s.assert_clean();
        }
    }
}

/// What a page looks like in the widest system fonts there are (a Linux desktop's DejaVu Sans;
/// Verdana where that is not installed).
fn wide_font(s: &Session) {
    let _: bool = s.eval(
        "(() => { const css = new CSSStyleSheet(); \
         css.replaceSync('* { font-family: \"DejaVu Sans\", Verdana, sans-serif !important; }'); \
         document.adoptedStyleSheets = [...document.adoptedStyleSheets, css]; return true; })()",
    );
}

#[test]
fn a_named_word_is_shown_whole_and_a_longer_one_ends_in_an_ellipsis() {
    let mut s = Session::new();
    for view in [SMALL, EN, WIDE] {
        s.open(WORDS, view);
        for look in ["own", "legible", "wide font"] {
            legible(&s, look == "legible");
            if look == "wide font" {
                wide_font(&s);
            }
            let cut: Vec<String> = s.eval(&format!(
                "[...document.querySelectorAll({})].filter(e => e.scrollWidth > e.clientWidth + 1)\
                 .map(e => e.closest('.readout').className + ': ' + e.textContent)",
                js_string(&at("words-whole", ".live-digits"))
            ));
            assert!(cut.is_empty(), "{} {look}: {cut:?}", view.width);
            // What no place holds stays inside its readout, and the page stays as wide as it is.
            let out: Vec<String> = s.eval(&format!(
                "[...document.querySelectorAll({})].filter(e => {{ const r = e.getBoundingClientRect(), o = e.closest('.readout').getBoundingClientRect(); \
                 return r.left < o.left - 0.5 || r.right > o.right + 0.5; }}).map(e => e.closest('.readout').textContent)",
                js_string(&at("words-odd", ":is(.live-number, .live-digits)"))
            ));
            assert!(out.is_empty(), "{} {look}: {out:?}", view.width);
            s.assert_no_overflow();
        }
    }
    // The whole text stays in the document, whatever is shown of it.
    let (text, cut, align): (String, bool, String) = s.eval(&format!(
        "(() => {{ const e = document.querySelector({}); const c = getComputedStyle(e); \
         return [e.textContent, c.textOverflow === 'ellipsis' && e.scrollWidth > e.clientWidth, c.textAlign]; }})()",
        js_string(&at("words-odd", ".words .live-digits"))
    ));
    assert_eq!(text.chars().count(), 60);
    assert!(cut);
    assert_eq!(align, "start");
    // A number is never cut: it has no ellipsis, it is smaller instead, and none lies under its unit.
    assert!(s.count(&at("words-odd", ".live-value:not(.words) .live-digits")) >= 7);
    let under = under_the_unit(&s, &at("words-odd", ".readout"));
    assert!(under.is_empty(), "{under:?}");
}

/// The digits of every number of `selector` that lie on its unit.
fn under_the_unit(s: &Session, selector: &str) -> Vec<String> {
    s.eval(&format!(
        "[...document.querySelectorAll({})].filter(r => {{ const u = r.querySelector('.live-unit'); \
         if (!u) return false; \
         const d = r.querySelector('.live-digits').getBoundingClientRect(), b = u.getBoundingClientRect(); \
         return d.right > b.left + 0.5 && d.left < b.right - 0.5 && d.top < b.bottom - 0.5 && b.top < d.bottom - 0.5; }}) \
         .map(r => r.className + ': ' + r.textContent)",
        js_string(selector)
    ))
}

#[test]
fn digits_never_lie_under_the_unit_and_a_missing_value_cuts_no_label_anew() {
    let mut s = Session::new();
    for view in [SMALL, WIDE] {
        s.open(WORDS, view);
        for wide in [false, true] {
            if wide {
                wide_font(&s);
            }
            let tight = at("words-tight", ".readout");
            assert_eq!(
                under_the_unit(&s, &tight),
                Vec::<String>::new(),
                "{} wide font {wide}",
                view.width
            );
            // The label of one whose value comes and goes is cut at one place. (Its width only: the
            // state that moves by design stands above it on this page.)
            let widths: Vec<f64> = s.eval(&format!(
                "new Promise(done => {{ const seen = new Set(); const e = document.querySelector({}); \
                 const end = performance.now() + 700; const read = () => {{ seen.add(e.getBoundingClientRect().width); \
                 performance.now() < end ? requestAnimationFrame(read) : done([...seen]); }}; read(); }})",
                js_string(&at("words-tight", ".readout:nth-child(3) .live-label"))
            ));
            assert_eq!(
                widths.len(),
                1,
                "{} wide font {wide}: {widths:?}",
                view.width
            );
        }
        s.assert_clean();
    }
}

#[test]
fn the_server_page_keeps_the_same_room() {
    let mut s = Session::new();
    for view in [SMALL, WIDE] {
        s.open_page(MAUD, view);
        let mut sizes: Vec<String> = s.eval(&format!(
            "[...document.querySelectorAll({})].map(r => ['.live-number', '.live-unit'].map(q => {{ \
             const b = r.querySelector(q).getBoundingClientRect(), o = r.getBoundingClientRect(); \
             return [b.left - o.left, b.top - o.top, b.width, b.height].map(Math.round); }}).join(' '))",
            js_string(&at("words-normal", ".readout"))
        ));
        assert_eq!(sizes.len(), 5);
        sizes.dedup();
        assert_eq!(sizes.len(), 1, "{sizes:?}");
        s.assert_clean();
    }
}

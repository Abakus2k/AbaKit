//! 0.10.0: the live displays, in headless Chrome under the production CSP. The Leptos pages are
//! `/data/readout` and the others of `pages/live.rs`, the maud twins stand on `/maud/live`.

use aba_browser_tests::{Session, View, js_string};

const EN: View = View::phone().lang("en");
const PALETTES: [&str; 5] = ["aba", "ember", "ocean", "plum", "contrast"];

/// The Leptos pages of this file.
const PAGES: [&str; 6] = [
    "/data/readout",
    "/data/gauge",
    "/data/status-lights",
    "/data/timeline",
    "/data/press",
    "/data/pictures",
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

/// The two twins draw the same (an arc is as high as its column is wide, so it is left out): the size
/// of every piece of a state's blocks. The two pages are not as wide as each other and a number is as
/// large as its place allows, so they get a place of one width on both.
fn sizes(s: &Session, state: &str, block: &str) -> Vec<Vec<f64>> {
    let _: bool = s.eval(&format!(
        "(() => {{ document.querySelector({}).parentElement.style.width = '800px'; return true; }})()",
        js_string(&at(state, block))
    ));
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

// ---- held buttons -----------------------------------------------------------------------------

/// The number the page counts at `id`.
fn counted(s: &Session, id: &str) -> u32 {
    s.text(&format!("#{id}")).trim().parse().expect("a count")
}

fn is_open(s: &Session, selector: &str) -> bool {
    s.eval(&format!(
        "document.querySelector({})?.open === true",
        js_string(selector)
    ))
}

#[test]
fn a_hold_button_acts_after_the_time_and_not_before() {
    let mut s = Session::new();
    s.open("/data/press", EN);
    let at_button = s.middle("#hold");
    let hint = at("hold", ".hold-hint");
    // Too short: nothing, and the hint stands out.
    s.mouse_button("left", at_button, true);
    s.sleep_ms(400);
    assert!(
        s.attr("#hold", "class")
            .unwrap_or_default()
            .contains("holding")
    );
    s.mouse_button("left", at_button, false);
    s.sleep_ms(900);
    assert_eq!(counted(&s, "held"), 0, "let go early");
    assert!(s.attr(&hint, "class").unwrap_or_default().contains("again"));
    // Leaving the button ends it (a mouse is pointer 1; another pointer's way says nothing).
    s.mouse_button("left", at_button, true);
    s.sleep_ms(200);
    s.eval_json(
        "document.querySelector('#hold').dispatchEvent(new PointerEvent('pointermove', \
         { bubbles: true, isPrimary: true, pointerId: 1, buttons: 1, clientX: 1, clientY: 1 }))",
    );
    s.sleep_ms(1100);
    s.mouse_button("left", at_button, false);
    assert_eq!(counted(&s, "held"), 0, "left the button");
    // Long enough: once, however long it is held.
    s.mouse_button("left", at_button, true);
    s.wait_until("document.querySelector('#held').textContent === '1'", 3000);
    s.sleep_ms(1200);
    s.mouse_button("left", at_button, false);
    s.sleep_ms(200);
    assert_eq!(counted(&s, "held"), 1);
    // The keyboard: Space and Enter, held and let go early.
    s.focus("#hold");
    s.hold_key(" ", 300);
    assert_eq!(counted(&s, "held"), 1, "Space let go early");
    s.hold_key(" ", 1400);
    assert_eq!(counted(&s, "held"), 2, "Space");
    s.hold_key("Enter", 1400);
    assert_eq!(counted(&s, "held"), 3, "Enter");
    let ax = s.ax_of("#hold");
    assert_eq!(
        (ax.role.as_str(), ax.name.as_str()),
        ("button", "Open the valve")
    );
    s.assert_clean();
}

#[test]
fn a_finger_holds_the_button_and_a_scroll_lets_go() {
    let mut s = Session::new();
    s.open("/data/press", EN);
    let (x, y) = s.middle("#hold");
    s.touch(0, &[(x, y)]);
    s.wait_until("document.querySelector('#held').textContent === '1'", 3000);
    s.touch(1, &[]);
    s.sleep_ms(300);
    assert_eq!(counted(&s, "held"), 1, "no click after it");
    assert!(!is_open(&s, &at("hold", "dialog")));
    assert_eq!(
        s.eval::<String>("String(getSelection())"),
        "",
        "no selection"
    );
    // A finger that scrolls the page away from under itself does not hold.
    s.touch(0, &[(x, y)]);
    for step in 1..=8 {
        s.touch(1, &[(x, y - 15.0 * f64::from(step))]);
    }
    s.sleep_ms(1200);
    s.touch(1, &[]);
    assert_eq!(counted(&s, "held"), 1, "scrolled");
    s.assert_clean();
}

#[test]
fn the_second_step_names_the_effect_and_a_held_key_does_not_answer_it() {
    let mut s = Session::new();
    s.open("/data/press", EN);
    let sheet = at("hold-confirm", "dialog");
    s.focus("#hold-confirm");
    // Held far beyond the time: the repeats go to the sheet and must not press its button.
    s.hold_key("Enter", 2600);
    assert!(is_open(&s, &sheet), "the sheet stays open");
    assert_eq!(counted(&s, "confirmed"), 0);
    assert!(s.text(&sheet).contains("The pump starts at once"));
    assert_eq!(s.focused().text, "Cancel");
    s.press("Escape");
    s.wait_until(
        &format!("!document.querySelector({}).open", js_string(&sheet)),
        2000,
    );
    assert_eq!(counted(&s, "confirmed"), 0, "Escape answers no");
    // The dialog sends its close event a moment later; it must not meet the next opening.
    s.sleep_ms(300);
    // A click without a press (a screen reader's) goes to the same question.
    let _: bool = s.eval("(document.querySelector('#hold-confirm').click(), true)");
    s.wait_until(
        &format!("document.querySelector({}).open", js_string(&sheet)),
        2000,
    );
    s.click(&at("hold-confirm", "dialog .btn.danger"));
    s.wait_until(
        "document.querySelector('#confirmed').textContent === '1'",
        2000,
    );
    assert!(!is_open(&s, &sheet));
    // Also where the hold has no second step.
    let _: bool = s.eval("(document.querySelector('#hold').click(), true)");
    s.wait_until(
        &format!(
            "document.querySelector({}).open",
            js_string(&at("hold", "dialog"))
        ),
        2000,
    );
    assert_eq!(counted(&s, "held"), 0);
    s.assert_clean();
}

#[test]
fn the_bar_goes_in_steps_with_reduced_motion() {
    let mut s = Session::new();
    s.reduced_motion(true);
    s.open("/data/press", EN);
    let point = s.middle("#hold");
    s.mouse_button("left", point, true);
    s.sleep_ms(100);
    let how: Vec<String> = s.eval(
        "(() => { const c = getComputedStyle(document.querySelector('#hold .hold-bar')); \
         return [c.transitionTimingFunction, c.transitionDuration]; })()",
    );
    s.mouse_button("left", point, false);
    assert!(how[0].starts_with("steps(4"), "{how:?}");
    assert_eq!(how[1], "1s");
}

#[test]
fn a_long_press_opens_the_menu_and_a_short_one_acts() {
    let mut s = Session::new();
    s.open("/data/press", EN);
    let button = at("long-press", ".btn");
    let open = format!(
        "document.querySelector({}).getAttribute('aria-expanded') === 'true'",
        js_string(&button)
    );
    let shut = format!("!({open})");
    let _: bool = s.eval(
        "(window.__menus = 0, addEventListener('contextmenu', \
         e => { if (!e.defaultPrevented) window.__menus += 1; }), true)",
    );
    // Short: the click.
    s.click(&button);
    assert_eq!(counted(&s, "played"), 1);
    assert!(s.eval::<bool>(&shut));
    // Long: the menu, no click, no selection.
    let (x, y) = s.middle(&button);
    s.touch(0, &[(x, y)]);
    s.wait_until(&open, 2000);
    s.sleep_ms(400);
    s.touch(1, &[]);
    s.sleep_ms(300);
    assert!(
        s.eval::<bool>(&open),
        "it stays open when the finger goes up"
    );
    assert_eq!(counted(&s, "played"), 1, "no click after a long press");
    assert_eq!(s.eval::<String>("String(getSelection())"), "");
    assert_eq!(s.focused().text, "Play from the start");
    s.press("Escape");
    s.wait_until(&shut, 2000);
    // The next short press acts again.
    s.click(&button);
    assert_eq!(counted(&s, "played"), 2);
    // A finger that moves on opens nothing.
    s.touch(0, &[(x, y)]);
    s.touch(1, &[(x + 25.0, y)]);
    s.sleep_ms(800);
    s.touch(1, &[]);
    assert!(s.eval::<bool>(&shut), "moved");
    // The mouse: its right button.
    s.mouse_button("right", (x, y), true);
    s.mouse_button("right", (x, y), false);
    s.wait_until(&open, 2000);
    s.press("Escape");
    s.wait_until(&shut, 2000);
    // The keyboard.
    s.focus(&button);
    s.press("Shift+F10");
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Play from the start'",
        2000,
    );
    s.press("Enter");
    s.wait_until(
        "document.querySelector('#chosen').textContent === '1'",
        2000,
    );
    assert_eq!(s.eval::<u32>("window.__menus"), 0, "the browser's own menu");
    s.assert_clean();
}

#[test]
fn a_long_press_on_an_icon_button_opens_a_sheet() {
    let mut s = Session::new();
    s.open("/data/press", EN);
    let sheet = at("long-press-sheet", "dialog");
    let (x, y) = s.middle("#with-sheet");
    s.touch(0, &[(x, y)]);
    s.wait_until(
        &format!("document.querySelector({}).open", js_string(&sheet)),
        2000,
    );
    s.touch(1, &[]);
    s.sleep_ms(400);
    assert!(is_open(&s, &sheet), "letting go does not close it");
    assert_eq!(counted(&s, "played"), 0);
    s.assert_clean();
}

#[test]
fn a_button_that_is_off_has_no_long_press() {
    let mut s = Session::new();
    s.open("/data/press", EN);
    let sheet = at("long-press-sheet", "dialog");
    let try_all = |selector: &str| {
        let point = s.middle(selector);
        s.touch(0, &[point]);
        s.sleep_ms(800);
        s.touch(1, &[]);
        s.mouse_button("right", point, true);
        s.mouse_button("right", point, false);
        s.sleep_ms(300);
        assert!(!is_open(&s, &sheet), "{selector}");
    };
    try_all("#long-off");
    try_all("#long-busy");
    // On when the finger comes, off before the time is over.
    let point = s.middle("#with-sheet");
    s.touch(0, &[point]);
    s.sleep_ms(100);
    let _: bool = s.eval("document.querySelector('#with-sheet').disabled = true");
    s.sleep_ms(800);
    s.touch(1, &[]);
    assert!(!is_open(&s, &sheet), "it became busy meanwhile");
    // On again: the same finger opens it.
    let _: bool = s.eval("(document.querySelector('#with-sheet').disabled = false, true)");
    s.touch(0, &[point]);
    s.wait_until(
        &format!("document.querySelector({}).open", js_string(&sheet)),
        2000,
    );
    s.touch(1, &[]);
    s.assert_clean();
}

// ---- pictures ---------------------------------------------------------------------------------

/// The counter's visible words.
fn position(s: &Session, inside: &str) -> String {
    s.eval(&format!(
        "document.querySelector({}).firstChild.textContent.trim()",
        js_string(&at("pictures", &format!("{inside} .photos-count")))
    ))
}

/// How the picture on the full screen stands now: its zoom and its shift, after the glide.
fn zoomed(s: &Session) -> Vec<f64> {
    s.sleep_ms(250);
    s.eval(
        "(() => { const m = new DOMMatrix(getComputedStyle(document.querySelector('.photos-full[open] .photos-move')).transform); \
         return [m.a, m.e, m.f].map(n => Math.round(n * 100) / 100); })()",
    )
}

/// A finger that goes from `from` to `to`.
fn stroke(s: &Session, from: (f64, f64), to: (f64, f64)) {
    s.touch(0, &[from]);
    for step in 1..=6 {
        let f = f64::from(step) / 6.0;
        s.touch(
            1,
            &[(from.0 + (to.0 - from.0) * f, from.1 + (to.1 - from.1) * f)],
        );
    }
    s.touch(1, &[]);
    s.sleep_ms(100);
}

#[test]
fn pictures_step_by_arrow_key_and_swipe_and_nothing_jumps() {
    let mut s = Session::new();
    s.open("/data/pictures", EN);
    let open = at("pictures", ".photos-open");
    let height = |s: &Session| -> f64 {
        s.eval(&format!(
            "document.querySelector({}).getBoundingClientRect().height",
            js_string(&open)
        ))
    };
    let before = height(&s);
    assert_eq!(position(&s, ".photos-bar"), "1 of 3");
    let next = at("pictures", "[aria-label='Next picture']");
    s.click(&next);
    assert_eq!(position(&s, ".photos-bar"), "2 of 3");
    assert_eq!(height(&s), before, "a tall picture takes the same place");
    // The keys, also at the end of the row, where the arrow is off but keeps the focus.
    s.press("ArrowRight");
    assert_eq!(position(&s, ".photos-bar"), "3 of 3");
    assert_eq!(s.attr(&next, "aria-disabled").as_deref(), Some("true"));
    assert_eq!(height(&s), before, "nor a missing one");
    s.press("ArrowRight");
    assert_eq!(position(&s, ".photos-bar"), "3 of 3");
    s.press("ArrowLeft");
    s.press("Home");
    assert_eq!(position(&s, ".photos-bar"), "1 of 3");
    // A finger: sideways steps and opens nothing.
    let (x, y) = s.middle(&open);
    stroke(&s, (x + 80.0, y), (x - 80.0, y + 5.0));
    assert_eq!(position(&s, ".photos-bar"), "2 of 3");
    stroke(&s, (x - 80.0, y), (x + 80.0, y + 5.0));
    assert_eq!(position(&s, ".photos-bar"), "1 of 3");
    assert!(!s.exists(".photos-full[open]"));
    assert_eq!(
        s.count(&at("picture-one", ".photos-bar")),
        0,
        "one picture needs no arrows"
    );
    s.assert_clean();
}

#[test]
fn a_picture_opens_full_screen_and_every_way_out_closes_it() {
    let mut s = Session::new();
    for view in [
        View::small_phone().lang("en").light(),
        View::desktop().lang("en").dark(),
    ] {
        s.open("/data/pictures", view);
        let open = at("pictures", ".photos-open");
        s.click(&open);
        s.wait_until("!!document.querySelector('.photos-full[open]')", 2000);
        let fills: bool = s.eval(
            "(() => { const r = document.querySelector('.photos-full').getBoundingClientRect(); \
             return r.left === 0 && r.top === 0 && Math.round(r.width) === innerWidth && Math.round(r.height) === innerHeight; })()",
        );
        assert!(fills, "the whole window");
        s.screenshot(&format!("picture-full-{}", view.slug()));
        let ax = s.ax_of(".photos-full[open]");
        assert_eq!(
            (ax.role.as_str(), ax.name.as_str()),
            ("dialog", "Three pictures")
        );
        // The step there is the step in the page.
        s.press("ArrowRight");
        assert_eq!(position(&s, ".photos-full"), "2 of 3");
        s.press("Escape");
        s.wait_until("!document.querySelector('.photos-full[open]')", 2000);
        assert_eq!(position(&s, ".photos-bar"), "2 of 3");
        assert_eq!(s.focused().class, "photos-open", "the focus goes back");
        // The step back in the history is over, so it cannot cancel the next page load.
        s.sleep_ms(300);
    }
    // Closed, and the history's step back (which closing takes) and its popstate are over: a
    // press within those milliseconds would open a layer that the late event closes.
    let shut = "!document.querySelector('.photos-full[open]') \
                && !String(history.state).startsWith('aba-layer')";
    s.wait_until(shut, 2000);
    s.sleep_ms(250);
    s.press("Enter");
    s.wait_until("!!document.querySelector('.photos-full[open]')", 2000);
    s.click(".photos-full[open] .photos-close");
    s.wait_until(shut, 2000);
    s.sleep_ms(250);
    s.press("Enter");
    s.wait_until("!!document.querySelector('.photos-full[open]')", 2000);
    s.sleep_ms(200);
    let _: bool = s.eval("(history.back(), true)");
    s.wait_until(shut, 2000);
    assert!(s.exists(&at("pictures", ".photos-open")), "the same page");
    s.assert_clean();
}

#[test]
fn a_full_screen_picture_zooms_by_fingers() {
    let mut s = Session::new();
    s.open("/data/pictures", EN);
    s.click(&at("pictures", ".photos-open"));
    s.wait_until("!!document.querySelector('.photos-full[open]')", 2000);
    let (x, y) = s.middle(".photos-full[open] .photos-stage");
    assert_eq!(zoomed(&s), [1.0, 0.0, 0.0]);
    // Two fingers go apart to three times their distance.
    s.touch(0, &[(x - 40.0, y)]);
    s.touch(1, &[(x - 40.0, y), (x + 40.0, y)]);
    for step in 1..=8 {
        let d = 40.0 + 10.0 * f64::from(step);
        s.touch(2, &[(x - d, y), (x + d, y)]);
    }
    s.touch(2, &[]);
    let after = zoomed(&s);
    assert!((after[0] - 3.0).abs() < 0.2, "a pinch: {after:?}");
    let page: f64 = s.eval("visualViewport.scale");
    assert_eq!(page, 1.0, "the page itself did not zoom");
    // One finger moves it, and does not step to the next picture.
    stroke(&s, (x + 60.0, y), (x - 60.0, y));
    let moved = zoomed(&s);
    assert!(moved[1] < after[1] - 80.0, "{after:?} then {moved:?}");
    assert_eq!(position(&s, ".photos-full"), "1 of 3");
    // A double tap goes back to rest, another one zooms in.
    let double = |s: &Session| {
        for _ in 0..2 {
            s.touch(0, &[(x, y)]);
            s.touch(1, &[]);
        }
    };
    double(&s);
    assert_eq!(zoomed(&s), [1.0, 0.0, 0.0]);
    double(&s);
    assert_eq!(zoomed(&s)[0], 2.5);
    s.sleep_ms(400);
    double(&s);
    assert_eq!(zoomed(&s)[0], 1.0);
    // At rest a finger steps.
    stroke(&s, (x + 80.0, y), (x - 80.0, y));
    assert_eq!(position(&s, ".photos-full"), "2 of 3");
    assert_eq!(zoomed(&s), [1.0, 0.0, 0.0]);
    s.assert_clean();
}

#[test]
fn a_full_screen_picture_zooms_without_a_touch_screen() {
    let mut s = Session::new();
    s.open("/data/pictures", View::desktop().lang("en"));
    s.click(&at("pictures", ".photos-open"));
    s.wait_until("!!document.querySelector('.photos-full[open]')", 2000);
    let out = ".photos-full[open] [aria-label='Zoom out']";
    assert_eq!(s.attr(out, "aria-disabled").as_deref(), Some("true"));
    s.click(".photos-full[open] [aria-label='Zoom in']");
    assert_eq!(zoomed(&s)[0], 1.5);
    assert_eq!(s.attr(out, "aria-disabled"), None);
    s.press("+");
    assert_eq!(zoomed(&s)[0], 2.25);
    s.press("ArrowRight");
    let moved = zoomed(&s);
    assert_eq!(moved[1], -60.0, "an arrow key moves the zoomed picture");
    assert_eq!(position(&s, ".photos-full"), "1 of 3");
    s.press("0");
    assert_eq!(zoomed(&s), [1.0, 0.0, 0.0]);
    let _: bool = s.eval(
        "(() => { const t = document.querySelector('.photos-full[open] .photos-stage'); const r = t.getBoundingClientRect(); \
         return !t.dispatchEvent(new WheelEvent('wheel', { bubbles: true, cancelable: true, deltaY: -200, \
         clientX: r.left + r.width / 2, clientY: r.top + r.height / 2 })); })()",
    );
    assert_eq!(zoomed(&s)[0], 1.49);
    s.press("0");
    s.press("ArrowRight");
    assert_eq!(position(&s, ".photos-full"), "2 of 3");
    s.assert_clean();
}

//! 0.11.0: the picture strip, the full screen on its own, the picker's preview and the upright
//! covers, in headless Chrome under the production CSP. The Leptos pages are
//! `/data/picture-strip`, `/data/picture-full`, `/data/picture-picker` and
//! `/widgets/portrait-covers` (`pages/v0110_pictures.rs`); the maud twins stand on
//! `/maud/v0110-pictures`.

use aba_browser_tests::{Session, View, js_string};
use chromiumoxide::cdp::browser_protocol::emulation::SetDeviceMetricsOverrideParams;

const EN: View = View::phone().lang("en");
const STRIP: &str = "/data/picture-strip";
const FULL: &str = "/data/picture-full";
const PICKER: &str = "/data/picture-picker";
const COVERS: &str = "/widgets/portrait-covers";

fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

/// A JavaScript expression for the first element of `selector`.
fn el(selector: &str) -> String {
    format!("document.querySelector({})", js_string(selector))
}

fn number(s: &Session, expression: &str) -> f64 {
    s.eval(expression)
}

fn truth(s: &Session, expression: &str) -> bool {
    s.eval(expression)
}

/// Clicks an element by script: what the page does while the modal screen covers it.
fn page_click(s: &Session, id: &str) {
    let _: bool = s.eval(&format!(
        "(document.getElementById({}).click(), true)",
        js_string(id)
    ));
}

/// A finger that goes from `from` to `to` in `steps` moves with `pause` ms between them.
fn stroke_at(s: &Session, from: (f64, f64), to: (f64, f64), steps: u32, pause: u64) {
    s.touch(0, &[from]);
    for step in 1..=steps {
        let f = f64::from(step) / f64::from(steps);
        s.sleep_ms(pause);
        s.touch(
            1,
            &[(from.0 + (to.0 - from.0) * f, from.1 + (to.1 - from.1) * f)],
        );
    }
    s.touch(1, &[]);
    s.sleep_ms(150);
}

fn stroke(s: &Session, from: (f64, f64), to: (f64, f64)) {
    stroke_at(s, from, to, 6, 0);
}

/// A flick that takes no time: the press and the release in one go, so a busy machine cannot
/// make it slow.
fn flick(s: &Session, selector: &str, dx: f64) {
    let _: bool = s.eval(&format!(
        "(() => {{ const t = {t}; const r = t.getBoundingClientRect(); \
         const x = r.left + r.width / 2, y = r.top + r.height / 2; \
         const at = (type, x) => t.dispatchEvent(new PointerEvent(type, \
           {{ bubbles: true, pointerType: 'touch', isPrimary: true, clientX: x, clientY: y }})); \
         at('pointerdown', x); at('pointerup', x + ({dx})); return true; }})()",
        t = el(selector)
    ));
    s.sleep_ms(150);
}

// ---- the pages are clean ----------------------------------------------------------------------

#[test]
fn the_picture_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    for page in [STRIP, FULL, PICKER, COVERS] {
        s.check_page(page);
    }
    for view in View::all() {
        s.open_page("/maud/v0110-pictures", view);
        s.assert_clean();
        s.assert_no_overflow();
        s.screenshot(&format!("maud-pictures-{}", view.slug()));
    }
}

/// Waits until a state holds `n` elements of `rest`.
fn count_of(s: &Session, state: &str, rest: &str, n: usize) {
    s.wait_until(
        &format!(
            "document.querySelectorAll({}).length === {n}",
            js_string(&at(state, rest))
        ),
        3000,
    );
}

// ---- the strip --------------------------------------------------------------------------------

/// The strip of a state, as a JavaScript expression.
fn strip(state: &str) -> String {
    el(&at(state, ".photos-strip"))
}

/// Which picture the strip shows by its scroll position (a fraction while it moves).
fn scrolled(s: &Session, state: &str) -> f64 {
    let e = strip(state);
    number(s, &format!("{e}.scrollLeft / {e}.clientWidth"))
}

/// Waits until the strip stands on picture `n` and, where it says so, the index is `n`.
fn stands_on(s: &Session, state: &str, n: u32) {
    let e = strip(state);
    s.wait_until(
        &format!("Math.abs({e}.scrollLeft - {n} * {e}.clientWidth) < 1.5"),
        4000,
    );
    if state == "strip" {
        s.wait_until(
            &format!("document.getElementById('strip-at').textContent === '{n}'"),
            4000,
        );
    }
}

/// Which dot of the strip is the filled one.
fn dot(s: &Session) -> f64 {
    number(
        s,
        &format!(
            "[...document.querySelectorAll({})].findIndex(d => d.classList.contains('now'))",
            js_string(&at("strip", ".photos-dot"))
        ),
    )
}

/// A swipe of the finger over the strip: `left` to the next picture, else to the one before.
fn swipe_strip(s: &Session, state: &str, left: bool) {
    let (x, y) = s.middle(&at(state, ".photos-strip"));
    let way = if left { -1.0 } else { 1.0 };
    stroke_at(s, (x - way * 130.0, y), (x + way * 130.0, y), 8, 16);
}

#[test]
fn a_swipe_moves_the_strip_and_it_stays_while_pictures_are_added_and_one_changes() {
    let mut s = Session::new();
    s.open(STRIP, EN);
    assert_eq!(s.count(&at("strip", ".photos-place")), 3);
    stands_on(&s, "strip", 0);
    swipe_strip(&s, "strip", true);
    stands_on(&s, "strip", 1);
    assert_eq!(dot(&s), 1.0);
    let e = strip("strip");
    // The browser's snap has come to rest.
    s.sleep_ms(600);
    let _: bool = s.eval(&format!(
        "(window.__place = {e}.children[1], window.__left = {e}.scrollLeft, true)"
    ));
    let kept = format!(
        "{e}.children[1] === window.__place && Math.abs({e}.scrollLeft - window.__left) < 1"
    );

    s.click("#strip-add");
    count_of(&s, "strip", ".photos-place", 4);
    s.sleep_ms(400);
    assert!(truth(&s, &kept), "a picture added at the end moved it");
    stands_on(&s, "strip", 1);
    count_of(&s, "strip", ".photos-dot", 4);

    let source = format!("{e}.children[1].querySelector('img').getAttribute('src')");
    let before: String = s.eval(&source);
    s.click("#strip-replace");
    s.sleep_ms(400);
    assert_ne!(s.eval::<String>(&source), before);
    assert!(
        truth(&s, &kept),
        "a changed source moved it or built it anew"
    );
    assert_eq!(dot(&s), 1.0);
    s.assert_clean();
}

#[test]
fn the_index_of_the_strip_is_two_way_and_the_arrow_keys_step() {
    let mut s = Session::new();
    s.open(STRIP, EN);
    // The app sets it: the strip goes there.
    s.click("#strip-third");
    stands_on(&s, "strip", 2);
    assert_eq!(dot(&s), 2.0);
    // A swipe writes it.
    swipe_strip(&s, "strip", false);
    stands_on(&s, "strip", 1);
    // One picture is a stop for Tab, the arrow keys go from there with the focus.
    let places = at("strip", ".photos-place[tabindex='0']");
    assert_eq!(s.count(&places), 1);
    s.focus(&places);
    let on = |s: &Session| {
        number(
            s,
            &format!(
                "[...{}.children].indexOf(document.activeElement)",
                strip("strip")
            ),
        )
    };
    assert_eq!(on(&s), 1.0);
    for (key, place) in [("ArrowRight", 2), ("ArrowLeft", 1), ("End", 2), ("Home", 0)] {
        s.press(key);
        stands_on(&s, "strip", place);
        assert_eq!(on(&s), f64::from(place), "{key}");
    }
    // The strip is built anew when the first pictures come after none: it stands where the index
    // says.
    s.click("#strip-empty");
    s.wait_until(&format!("!{}", strip("strip")), 3000);
    s.click("#strip-third");
    for _ in 0..3 {
        s.click("#strip-add");
    }
    count_of(&s, "strip", ".photos-place", 3);
    stands_on(&s, "strip", 2);
    s.assert_clean();

    // With a mouse the arrows over the edges do it; the one at the end is off.
    s.open(STRIP, View::desktop().lang("en"));
    let next = at("strip", "[aria-label='Next picture']");
    let previous = at("strip", "[aria-label='Previous picture']");
    // Hidden only where no pointer can press them (which a headless browser may report).
    assert!(truth(
        &s,
        &format!(
            "(getComputedStyle(document.querySelector({})).display === 'none') \
             === matchMedia('(hover: none) and (pointer: coarse)').matches",
            js_string(&at("strip", ".photos-side"))
        ),
    ));
    let _: bool = s.eval(
        "(document.querySelectorAll('.photos-side').forEach(e => e.style.display = 'block'), true)",
    );
    s.screenshot("strip-arrows");
    assert_eq!(s.attr(&previous, "aria-disabled").as_deref(), Some("true"));
    s.click(&next);
    stands_on(&s, "strip", 1);
    s.click(&next);
    stands_on(&s, "strip", 2);
    assert_eq!(s.attr(&next, "aria-disabled").as_deref(), Some("true"));
    s.assert_clean();
}

#[test]
fn a_strip_shows_each_picture_in_its_shape_and_counts_above_five() {
    let mut s = Session::new();
    s.open(STRIP, EN);
    let height = |i: u32| {
        number(
            &s,
            &format!(
                "{}.children[{i}].querySelector('img').getBoundingClientRect().height",
                strip("strip")
            ),
        )
    };
    let width = number(&s, &format!("{}.clientWidth", strip("strip")));
    assert!(
        (height(0) - width * 2.0 / 3.0).abs() < 2.0,
        "wide: {}",
        height(0)
    );
    assert!(
        (height(1) - (width * 1.5).min(560.0)).abs() < 2.0,
        "upright, at most 70vh: {}",
        height(1)
    );
    // Seven pictures: a counter in place of the dots, also without their sizes.
    let tag = at("strip-many", ".photos-tag");
    assert_eq!(s.count(&at("strip-many", ".photos-dot")), 0);
    assert!(s.text(&tag).starts_with("1 of 7"), "{}", s.text(&tag));
    swipe_strip(&s, "strip-many", true);
    stands_on(&s, "strip-many", 1);
    assert!(s.text(&tag).starts_with("2 of 7"), "{}", s.text(&tag));
    // A new width: the strip stays on its picture.
    resize(&s, 700, 800);
    s.sleep_ms(400);
    stands_on(&s, "strip-many", 1);
    assert!((scrolled(&s, "strip-many") - 1.0).abs() < 0.01);
    s.assert_clean();
}

#[test]
fn a_picture_of_the_strip_opens_the_full_screen_and_the_strip_follows_it() {
    let mut s = Session::new();
    s.open(STRIP, EN);
    s.focus(&at("strip", ".photos-place[tabindex='0']"));
    s.press("Enter");
    s.wait_until("!!document.querySelector('.photos-full[open]')", 2000);
    s.sleep_ms(200);
    s.press("ArrowRight");
    s.press("ArrowRight");
    s.wait_until(
        "document.getElementById('strip-at').textContent === '2'",
        2000,
    );
    s.press("Escape");
    s.wait_until("!document.querySelector('.photos-full[open]')", 2000);
    s.sleep_ms(400);
    stands_on(&s, "strip", 2);
    assert!(
        truth(
            &s,
            &format!("document.activeElement === {}.children[2]", strip("strip"))
        ),
        "the focus is on the picture that was left: {:?}",
        s.focused()
    );
    // A tap on the picture in view opens it.
    s.click(&format!(
        "{} .photos-place:nth-child(3)",
        at("strip", ".photos-strip")
    ));
    s.wait_until("!!document.querySelector('.photos-full[open]')", 2000);
    assert_eq!(
        s.attr(".photos-full[open] .photos-move img", "alt")
            .as_deref(),
        Some("Picture 3")
    );
    s.assert_clean();
}

// ---- the full screen on its own ---------------------------------------------------------------

const OPEN: &str = "!!document.querySelector('.photos-full[open]')";
const SHUT: &str = "!document.querySelector('.photos-full[open]') \
                    && !String(history.state).startsWith('aba-layer')";

/// The alternative text of the picture on the full screen.
fn alt(s: &Session) -> String {
    s.eval("document.querySelector('.photos-full[open] .photos-move img').alt")
}

/// How the picture on the full screen stands now: its zoom and its shift, after the glide.
fn zoomed(s: &Session) -> Vec<f64> {
    s.sleep_ms(250);
    s.eval(
        "(() => { const m = new DOMMatrix(getComputedStyle(document.querySelector('.photos-full[open] .photos-move')).transform); \
         return [m.a, m.e, m.f].map(n => Math.round(n * 100) / 100); })()",
    )
}

/// The full screen of the page's button, open and ready.
fn open_full(s: &mut Session, view: View) {
    s.open(FULL, view);
    s.click("#full-open");
    s.wait_until(OPEN, 2000);
    s.wait_until(
        "document.activeElement?.classList.contains('photos-close') \
         && (document.querySelector('.photos-full[open] .photos-move img')?.naturalWidth ?? 0) > 0",
        2000,
    );
}

#[test]
fn the_app_opens_the_full_screen_and_saves_and_adds_under_the_picture() {
    let mut s = Session::new();
    open_full(&mut s, EN);
    let ax = s.ax_of(".photos-full[open]");
    assert_eq!(
        (ax.role.as_str(), ax.name.as_str()),
        ("dialog", "Made pictures")
    );
    let save = ".photos-full[open] a.photos-save";
    let shown_src =
        "document.querySelector('.photos-full[open] .photos-move img').getAttribute('src')";
    assert_eq!(s.attr(save, "aria-label").as_deref(), Some("Save picture"));
    assert_eq!(s.attr(save, "href"), Some(s.eval::<String>(shown_src)));
    assert_eq!(s.attr(save, "download").as_deref(), Some("picture-1.svg"));
    assert_eq!(s.text("#full-about"), "Place 1: Picture 1");
    s.press("ArrowRight");
    assert_eq!(s.text("#full-about"), "Place 2: Picture 2");
    assert_eq!(s.text("#full-at"), "1");
    assert_eq!(s.attr(save, "download").as_deref(), Some("picture-2.svg"));
    s.screenshot("picture-full-footer");
    // The app's own field keeps its keys.
    s.focus("#full-note");
    s.press("ArrowRight");
    assert_eq!(s.text("#full-at"), "1");

    // The largest zoom is the app's.
    s.focus(".photos-full[open] .photos-close");
    for _ in 0..8 {
        s.press("+");
    }
    assert_eq!(zoomed(&s)[0], 4.0);
    assert_eq!(
        s.attr(".photos-full[open] [aria-label='Zoom in']", "aria-disabled")
            .as_deref(),
        Some("true")
    );
    // Pictures added around it do not move the reader, nor the zoom.
    page_click(&s, "full-prepend");
    page_click(&s, "full-add");
    s.sleep_ms(200);
    assert_eq!(alt(&s), "Picture 2");
    assert_eq!(zoomed(&s)[0], 4.0);
    assert_eq!(s.text("#full-at"), "2");
    assert_eq!(s.text("#full-about"), "Place 3: Picture 2");
    // Its source changes (it was made again): the new one, at rest.
    s.press("0");
    s.press("Home");
    s.press("ArrowRight");
    s.press("+");
    assert_eq!(zoomed(&s)[0], 1.5);
    let before = alt(&s);
    page_click(&s, "full-replace");
    s.sleep_ms(200);
    assert_ne!(alt(&s), before);
    assert_eq!(zoomed(&s)[0], 1.0);
    assert_eq!(s.text("#full-at"), "1");

    // The shown one is removed by the button under it: its neighbour shows, the keys go on.
    let neighbour = s.eval::<String>(shown_src);
    s.click("#full-discard");
    s.sleep_ms(200);
    assert_ne!(s.eval::<String>(shown_src), neighbour);
    assert_eq!(s.text("#full-at"), "1");
    // A toast of the app shows on the screen, not behind it.
    s.wait_for(".photos-full[open] .toasts .toast", 2000);
    assert!(
        truth(
            &s,
            "document.querySelector('.photos-full[open]').contains(document.activeElement)"
        ),
        "the focus stays in the screen: {:?}",
        s.focused()
    );
    s.press("ArrowRight");
    assert_eq!(s.text("#full-at"), "2");

    // The list is emptied: it closes and the focus is back on what opened it.
    page_click(&s, "full-empty");
    s.wait_until(SHUT, 3000);
    s.wait_until("document.activeElement?.id === 'full-open'", 2000);
    s.assert_clean();
}

#[test]
fn escape_resets_the_zoom_first_and_back_closes_the_screen() {
    let mut s = Session::new();
    open_full(&mut s, EN);
    s.press("+");
    assert_eq!(zoomed(&s)[0], 1.5);
    s.press("Escape");
    assert_eq!(zoomed(&s)[0], 1.0);
    assert!(truth(&s, OPEN), "the first Escape puts the picture back");
    s.press("Escape");
    s.wait_until(SHUT, 3000);
    s.wait_until("document.activeElement?.id === 'full-open'", 2000);
    s.sleep_ms(300);
    s.click("#full-open");
    s.wait_until(OPEN, 2000);
    s.sleep_ms(200);
    let _: bool = s.eval("(history.back(), true)");
    s.wait_until(SHUT, 3000);
    assert!(truth(&s, "location.pathname === '/data/picture-full'"));
    s.wait_until("document.activeElement?.id === 'full-open'", 2000);
    s.assert_clean();
}

/// A pointer of one finger on the full screen's stage (the protocol's touch input cannot lift one
/// finger of two).
fn finger(s: &Session, kind: &str, id: u32, x: f64, y: f64) {
    let _: bool = s.eval(&format!(
        "(document.querySelector('.photos-full[open] .photos-stage').dispatchEvent(new PointerEvent('pointer{kind}', \
         {{ bubbles: true, pointerType: 'touch', pointerId: {id}, isPrimary: {}, clientX: {x}, clientY: {y} }})), true)",
        id == 11
    ));
}

#[test]
fn what_is_left_of_a_pinch_moves_nothing() {
    let mut s = Session::new();
    open_full(&mut s, EN);
    let (x, y) = s.middle(".photos-full[open] .photos-stage");
    // Two fingers touch and hold still, one lifts, the other goes on far to the side.
    finger(&s, "down", 11, x + 60.0, y);
    finger(&s, "down", 12, x - 40.0, y);
    finger(&s, "up", 12, x - 40.0, y);
    finger(&s, "move", 11, x - 120.0, y);
    assert_eq!(zoomed(&s), [1.0, 0.0, 0.0], "it is not dragged");
    finger(&s, "up", 11, x - 120.0, y);
    s.sleep_ms(200);
    assert_eq!(s.text("#full-at"), "0", "and does not step");
    // A finger that was alone from the start drags it.
    finger(&s, "down", 11, x + 60.0, y);
    finger(&s, "move", 11, x - 120.0, y);
    assert_eq!(zoomed(&s), [1.0, -180.0, 0.0]);
    finger(&s, "up", 11, x - 120.0, y);
    s.sleep_ms(200);
    assert_eq!(s.text("#full-at"), "1");
    s.assert_clean();
}

#[test]
fn a_short_flick_and_a_slow_long_swipe_both_step() {
    let mut s = Session::new();
    open_full(&mut s, EN);
    let (x, y) = s.middle(".photos-full[open] .photos-stage");
    flick(&s, ".photos-full[open] .photos-stage", -50.0);
    assert_eq!(s.text("#full-at"), "1", "a flick of 50 px");
    stroke_at(&s, (x + 80.0, y), (x - 80.0, y), 6, 160);
    assert_eq!(s.text("#full-at"), "2", "160 px in a second");
    stroke_at(&s, (x + 25.0, y), (x - 25.0, y), 4, 120);
    assert_eq!(s.text("#full-at"), "2", "50 px slowly is no swipe");
    s.assert_clean();

    // The picture in the page's frame takes the same two.
    s.open("/data/pictures", EN);
    let open = at("pictures", ".photos-open");
    let count = at("pictures", ".photos-bar .photos-count");
    let (x, y) = s.middle(&open);
    flick(&s, &open, -50.0);
    assert!(s.text(&count).starts_with("2 of 3"), "{}", s.text(&count));
    stroke_at(&s, (x + 80.0, y), (x - 80.0, y), 6, 160);
    assert!(s.text(&count).starts_with("3 of 3"), "{}", s.text(&count));
    s.assert_clean();
}

#[test]
fn enter_after_a_swipe_opens_the_picture() {
    let mut s = Session::new();
    s.open("/data/pictures", EN);
    let open = at("pictures", ".photos-open");
    let (x, y) = s.middle(&open);
    stroke(&s, (x + 80.0, y), (x - 80.0, y));
    assert!(!truth(&s, OPEN), "the swipe itself opens nothing");
    s.focus(&open);
    s.press("Enter");
    s.wait_until(OPEN, 2000);
    s.assert_clean();
}

/// Gives the page another viewport, without loading it again.
fn resize(s: &Session, width: i64, height: i64) {
    let metrics = SetDeviceMetricsOverrideParams::new(width, height, 1.0, true);
    s.block_on(s.page().execute(metrics)).expect("the viewport");
}

#[test]
fn a_zoomed_picture_stays_in_the_frame_when_the_window_turns() {
    let mut s = Session::new();
    open_full(&mut s, EN);
    s.press("+");
    s.press("+");
    for _ in 0..10 {
        s.press("ArrowLeft");
    }
    let before = zoomed(&s);
    assert!(before[1] > 100.0, "at the edge: {before:?}");
    resize(&s, 800, 390);
    s.sleep_ms(400);
    let after = zoomed(&s);
    // The room to each side now: what the zoomed picture is wider than the stage, halved.
    let room: f64 = s.eval(&format!(
        "(() => {{ const st = document.querySelector('.photos-full[open] .photos-stage'); \
         const img = st.querySelector('img'); \
         const fit = Math.min(st.clientWidth / img.naturalWidth, st.clientHeight / img.naturalHeight); \
         return Math.max(0, (img.naturalWidth * fit * {} - st.clientWidth) / 2); }})()",
        after[0]
    ));
    assert!(
        after[1].abs() <= room + 1.0,
        "{before:?} {after:?} room {room}"
    );
    s.assert_clean();
}

#[test]
fn a_version_that_does_not_load_is_stood_in_for() {
    let mut s = Session::new();
    s.open(FULL, EN);
    s.click("#versions-open");
    s.wait_until(OPEN, 2000);
    let large = ".photos-full[open] img.photos-large";
    let small = ".photos-full[open] .photos-move img:not(.photos-large)";
    let save = ".photos-full[open] a.photos-save";
    let settled = "!document.querySelector('.photos-full[open] .photos-wait')";

    // Both load: the large one lies over the small one, and it is the one saved.
    s.wait_until(settled, 3000);
    assert_eq!(s.attr(large, "class").as_deref(), Some("img photos-large"));
    assert_eq!(s.attr(small, "alt").as_deref(), Some("Both versions"));
    assert_eq!(s.attr(save, "href"), s.attr(large, "src"));
    // No large one: the small one stays, and is saved.
    s.press("ArrowRight");
    s.wait_until(&format!("!{}", el(large)), 3000);
    s.wait_until(settled, 3000);
    assert_eq!(s.attr(small, "alt").as_deref(), Some("No large version"));
    assert_eq!(s.attr(save, "href"), s.attr(small, "src"));
    // No small one: the large one carries the name.
    s.press("ArrowRight");
    s.wait_until(&format!("!{}", el(small)), 3000);
    s.wait_until(settled, 3000);
    assert_eq!(s.attr(large, "alt").as_deref(), Some("No small version"));
    assert!(!s.exists(".photos-full[open] .img-fallback"));
    // Neither: a calm frame, nothing to zoom, nothing to save.
    s.press("ArrowRight");
    s.wait_for(".photos-full[open] .img-fallback", 3000);
    assert_eq!(
        s.attr(".photos-full[open] .img-fallback", "aria-label")
            .as_deref(),
        Some("No version at all")
    );
    s.wait_until(settled, 3000);
    for name in ["Zoom in", "Zoom out"] {
        let button = format!(".photos-full[open] [aria-label='{name}']");
        assert_eq!(s.attr(&button, "aria-disabled").as_deref(), Some("true"));
    }
    assert_eq!(s.attr(save, "href"), None);
    assert_eq!(s.attr(save, "aria-disabled").as_deref(), Some("true"));
    s.press("+");
    assert_eq!(zoomed(&s), [1.0, 0.0, 0.0]);
    s.assert_clean();
}

#[test]
fn a_swipe_on_the_full_screen_is_not_the_sheets() {
    let mut s = Session::new();
    s.open(FULL, EN);
    s.click("#in-sheet-open");
    s.wait_for("dialog.sheet[open]", 2000);
    s.click("#in-sheet-look");
    s.wait_until(OPEN, 2000);
    s.sleep_ms(300);
    let (x, y) = s.middle(".photos-full[open] .photos-stage");
    stroke(&s, (x + 100.0, y), (x - 100.0, y));
    assert_eq!(alt(&s), "Picture 2");
    assert_eq!(s.text("dialog.sheet[open] h2"), "Item 2");
    s.press("ArrowRight");
    assert_eq!(alt(&s), "Picture 3");
    assert_eq!(s.text("dialog.sheet[open] h2"), "Item 2");
    s.press("Escape");
    s.wait_until("!document.querySelector('.photos-full[open]')", 3000);
    assert!(s.exists("dialog.sheet[open]"), "the sheet stays");
    s.assert_clean();
}

// ---- the picker's preview ---------------------------------------------------------------------

/// Puts an upright picture that says `name` into a file input, as a person picking it does.
fn pick(s: &Session, picker: &str, name: &str) {
    let _: bool = s.eval(&format!(
        "(() => {{ const input = document.querySelector({sel}); \
         const svg = \"<svg xmlns='http://www.w3.org/2000/svg' width='200' height='300'><title>\" + {name} + \"</title><rect width='200' height='300' fill='gray'/></svg>\"; \
         const data = new DataTransfer(); \
         data.items.add(new File([svg], {name} + '.svg', {{ type: 'image/svg+xml' }})); \
         input.files = data.files; \
         input.dispatchEvent(new Event('change', {{ bubbles: true }})); return true; }})()",
        sel = js_string(&format!("{picker} input[type='file']")),
        name = js_string(name),
    ));
}

/// Holds back the next read of a file by `ms`.
fn slow_read(s: &Session, ms: u64) {
    let _: bool = s.eval(&format!(
        "(() => {{ const real = FileReader.prototype.readAsDataURL; \
         FileReader.prototype.readAsDataURL = function (file) {{ \
         FileReader.prototype.readAsDataURL = real; \
         setTimeout(() => real.call(this, file), {ms}); }}; return true; }})()"
    ));
}

/// The name written into the previewed picture.
fn previewed(s: &Session, picker: &str) -> String {
    s.eval(&format!(
        "atob(document.querySelector({}).src.split(',')[1]).match(/<title>(.*?)<\\/title>/)[1]",
        js_string(&format!("{picker} img.image-picker-preview"))
    ))
}

#[test]
fn an_upright_picture_is_previewed_whole_and_in_its_shape() {
    let mut s = Session::new();
    s.open(PICKER, EN);
    let size = |s: &Session, name: &str| -> Vec<f64> {
        s.eval(&format!(
            "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); \
             return [Math.round(r.width), Math.round(r.height)]; }})()",
            js_string(&format!("#picker-{name} .image-picker-preview"))
        ))
    };
    // The frame that stands in for the picture has the preview's shape already.
    assert_eq!(size(&s, "shaped"), [160.0, 240.0]);
    assert_eq!(size(&s, "contain"), [160.0, 160.0]);
    for name in ["contain", "shaped", "plain"] {
        pick(&s, &format!("#picker-{name}"), name);
        s.wait_for(&format!("#picker-{name} img.image-picker-preview"), 3000);
    }
    let fit = |name: &str| -> String {
        s.eval(&format!(
            "getComputedStyle(document.querySelector({})).objectFit",
            js_string(&format!("#picker-{name} img.image-picker-preview"))
        ))
    };
    assert_eq!(fit("contain"), "contain");
    assert_eq!(fit("shaped"), "contain");
    assert_eq!(fit("plain"), "cover");
    assert_eq!(size(&s, "contain"), [160.0, 160.0]);
    assert_eq!(size(&s, "shaped"), [160.0, 240.0]);
    s.screenshot("picker-shapes");
    s.assert_clean();
}

#[test]
fn a_slow_earlier_read_does_not_win_and_remove_does() {
    let mut s = Session::new();
    s.open(PICKER, EN);
    let picker = "#picker-plain";
    slow_read(&s, 700);
    pick(&s, picker, "slow");
    pick(&s, picker, "quick");
    s.wait_for(&format!("{picker} img.image-picker-preview"), 3000);
    s.sleep_ms(1100);
    assert_eq!(previewed(&s, picker), "quick");
    // Removed while a new one is still read: it stays removed.
    slow_read(&s, 700);
    pick(&s, picker, "late");
    s.click(&format!("{picker} .btn.ghost"));
    s.sleep_ms(1100);
    assert!(
        !s.exists(&format!("{picker} img.image-picker-preview")),
        "the removed picture came back"
    );
    s.assert_clean();
}

#[test]
fn a_read_that_ends_after_the_picker_is_closed_breaks_nothing() {
    let mut s = Session::new();
    s.open(PICKER, EN);
    let picker = at("closing", "");
    slow_read(&s, 700);
    pick(&s, &picker, "gone");
    s.click("#closing-toggle");
    assert!(!s.exists(&at("closing", ".image-picker")));
    s.sleep_ms(1100);
    assert_eq!(s.text("#closing-files"), "0");
    // The page still works.
    s.click("#closing-toggle");
    pick(&s, &picker, "again");
    s.wait_until(
        "document.getElementById('closing-files').textContent === '1'",
        3000,
    );
    s.assert_clean();
}

// ---- the upright covers -----------------------------------------------------------------------

#[test]
fn upright_covers_show_the_whole_picture_in_both_twins() {
    let mut s = Session::new();
    let view = View::small_phone().lang("en");
    let shapes = |s: &Session| -> Vec<f64> {
        s.eval(&format!(
            "[...document.querySelectorAll({})].map(c => {{ const r = c.getBoundingClientRect(); \
             return Math.round(r.height / r.width * 100) / 100; }})",
            js_string(&at("portraits", ".tile-cover"))
        ))
    };
    let tops = |s: &Session| -> Vec<f64> {
        s.eval(&format!(
            "[...document.querySelectorAll({})].map(c => Math.round(c.getBoundingClientRect().top))",
            js_string(&at("portraits", "a.tile"))
        ))
    };
    let fits = |s: &Session| -> Vec<String> {
        s.eval(&format!(
            "[...document.querySelectorAll({})].map(c => getComputedStyle(c).objectFit)",
            js_string(&at("portraits", ".tile-cover img"))
        ))
    };
    s.open(COVERS, view);
    assert_eq!(shapes(&s), [1.5, 1.5, 1.5]);
    assert_eq!(fits(&s), ["contain", "contain"]);
    let rows = tops(&s);
    assert_eq!(rows[0], rows[1], "two across a small phone");
    s.assert_clean();

    s.open_page("/maud/v0110-pictures", view);
    assert_eq!(shapes(&s), [1.5, 1.5]);
    assert_eq!(fits(&s), ["contain"]);
    let rows = tops(&s);
    assert_eq!(rows[0], rows[1]);
    s.assert_clean();
}

// ---- the strip of a page without a script -----------------------------------------------------

#[test]
fn the_maud_strip_snaps_scrolls_by_keyboard_and_opens_its_pictures() {
    let mut s = Session::new();
    s.open_page("/maud/v0110-pictures", EN);
    let e = el(&at("strip", ".photo-strip"));
    // Where each picture starts, seen from the first.
    let starts: Vec<f64> = s.eval(&format!(
        "[...{e}.children].map(f => f.offsetLeft - {e}.children[0].offsetLeft)"
    ));
    let stands = |s: &Session, i: usize| {
        s.wait_until(
            &format!("Math.abs({e}.scrollLeft - {}) < 2", starts[i]),
            4000,
        );
    };
    // Let go in between: it goes to a whole picture.
    let _: bool = s.eval(&format!(
        "({e}.scrollBy({{ left: {e}.clientWidth * 0.7 }}), true)"
    ));
    stands(&s, 1);
    let _: bool = s.eval(&format!("({e}.scrollTo({{ left: 0 }}), true)"));
    stands(&s, 0);
    // The keys: an arrow scrolls it to the next one, Tab brings the next link into view.
    s.focus(&at("strip", ".photo-strip-item:nth-child(1) a"));
    s.press("ArrowRight");
    stands(&s, 1);
    s.press("Tab");
    s.press("Tab");
    stands(&s, 2);
    let hrefs: Vec<String> = s.eval(&format!(
        "[...{e}.querySelectorAll('a')].map(a => a.getAttribute('href'))"
    ));
    assert_eq!(hrefs, ["/icon.svg?one", "/icon.svg?two", "/icon.svg?three"]);
    assert_eq!(s.focused().tag, "a");
    s.assert_clean();
    s.press("Enter");
    s.wait_until(
        "location.pathname + location.search === '/icon.svg?three'",
        5000,
    );
}

// ---- what the review of 0.11.0 found ----------------------------------------------------------

#[test]
fn the_footer_of_one_picture_does_not_stand_under_the_next() {
    let mut s = Session::new();
    open_full(&mut s, EN);
    s.focus("#full-note");
    s.type_text("about the first");
    page_click(&s, "full-add");
    s.sleep_ms(200);
    let note = "document.getElementById('full-note').value";
    assert_eq!(
        s.eval::<String>(note),
        "about the first",
        "the same picture"
    );
    s.click(".photos-full[open] [aria-label='Next picture']");
    s.wait_until(
        "document.getElementById('full-at').textContent === '1'",
        2000,
    );
    assert_eq!(s.eval::<String>(note), "", "typed for the picture before");
    s.assert_clean();
}

#[test]
fn a_removed_last_picture_does_not_pull_the_strip_along_later() {
    let mut s = Session::new();
    s.open(STRIP, EN);
    s.click("#strip-third");
    stands_on(&s, "strip", 2);
    s.click("#strip-drop");
    stands_on(&s, "strip", 1);
    s.click("#strip-add");
    count_of(&s, "strip", ".photos-place", 3);
    s.sleep_ms(500);
    stands_on(&s, "strip", 1);
    s.assert_clean();
}

#[test]
fn a_strip_that_was_hidden_shows_the_place_of_the_index_again() {
    let mut s = Session::new();
    s.open(STRIP, EN);
    stands_on(&s, "strip", 0);
    s.sleep_ms(300);
    let hide = |s: &Session, how: &str| {
        let _: bool = s.eval(&format!(
            "({}.closest('.photos').style.display = {}, true)",
            strip("strip"),
            js_string(how)
        ));
        s.sleep_ms(300);
    };
    hide(&s, "none");
    page_click(&s, "strip-third");
    s.sleep_ms(300);
    hide(&s, "");
    stands_on(&s, "strip", 2);
    s.assert_clean();
}

#[test]
fn an_index_set_before_the_pictures_arrive_is_kept() {
    let mut s = Session::new();
    open_full(&mut s, EN);
    s.press("ArrowRight");
    s.press("ArrowRight");
    assert_eq!(s.text("#full-at"), "2");
    s.press("Escape");
    s.wait_until(SHUT, 3000);
    page_click(&s, "full-empty");
    s.sleep_ms(300);
    s.click("#full-open");
    s.wait_until(OPEN, 2000);
    s.sleep_ms(200);
    // Nothing to save yet, not what was shown before the list was emptied.
    let save = ".photos-full[open] a.photos-save";
    assert_eq!(s.attr(save, "href"), None);
    assert_eq!(s.attr(save, "aria-disabled").as_deref(), Some("true"));
    for _ in 0..3 {
        page_click(&s, "full-add");
        s.sleep_ms(200);
    }
    assert_eq!(s.text("#full-at"), "2");
    assert_eq!(s.text("#full-about"), "Place 3: Picture 13");
    s.assert_clean();
}

#[test]
fn a_dialog_over_the_content_under_the_picture_keeps_its_keys() {
    let mut s = Session::new();
    open_full(&mut s, EN);
    let _: bool = s.eval(
        "(() => { const d = document.createElement('dialog'); d.id = 'asked'; \
         d.append(document.createElement('button')); \
         document.querySelector('.photos-full[open] .photos-extra').append(d); d.showModal(); \
         return true; })()",
    );
    s.press("ArrowRight");
    s.press("End");
    s.sleep_ms(200);
    assert_eq!(s.text("#full-at"), "0");
    s.assert_clean();
}

#[test]
fn a_viewer_hands_its_full_screen_the_app_parts_and_keeps_the_focus_when_emptied() {
    let mut s = Session::new();
    s.open(STRIP, EN);
    s.click(&at("strip-many", ".photos-place"));
    s.wait_until(OPEN, 2000);
    s.wait_for(".photos-full[open] a.photos-save[href]", 3000);
    assert_eq!(s.text("#many-about"), "Place 1");
    for _ in 0..8 {
        s.press("+");
    }
    assert_eq!(zoomed(&s)[0], 3.0);
    s.press("Escape");
    s.press("Escape");
    s.wait_until(SHUT, 3000);
    s.sleep_ms(300);
    // The list of an open viewer is emptied: it closes and the focus stays with the viewer.
    s.click(&at("strip", ".photos-place"));
    s.wait_until(OPEN, 2000);
    s.sleep_ms(200);
    page_click(&s, "strip-empty");
    s.wait_until(SHUT, 3000);
    s.wait_until("document.activeElement?.classList.contains('photos')", 2000);
    s.assert_clean();
}

#[test]
fn the_neighbours_are_loaded_ahead_and_a_swipe_down_closes() {
    let mut s = Session::new();
    s.open(FULL, EN);
    // Every address a script gives an image of its own.
    let _: bool = s.eval(
        "(() => { const own = Object.getOwnPropertyDescriptor(HTMLImageElement.prototype, 'src'); \
         window.__ahead = []; \
         Object.defineProperty(HTMLImageElement.prototype, 'src', { configurable: true, get: own.get, \
           set(v) { if (!this.isConnected) window.__ahead.push(v); own.set.call(this, v); } }); \
         return true; })()",
    );
    s.click("#full-open");
    s.wait_until(OPEN, 2000);
    s.wait_until("window.__ahead.some(v => v.includes('%3E2%3C'))", 2000);
    s.sleep_ms(300);
    let (x, y) = s.middle(".photos-full[open] .photos-stage");
    stroke_at(&s, (x, y + 80.0), (x, y - 80.0), 6, 16);
    assert!(truth(&s, OPEN), "upwards closes nothing");
    stroke_at(&s, (x, y - 80.0), (x + 20.0, y + 90.0), 6, 16);
    s.wait_until(SHUT, 3000);
    s.assert_clean();
}

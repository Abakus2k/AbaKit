//! 0.8.0: the browse widgets, in headless Chrome under the production CSP. Icon-only chips
//! (`/widgets/browse`), ScrollMore (`/widgets/scroll-more`, `/widgets/scroll-more-short`), the
//! sheet's pager (`/flows/sheet-pager`) and the fallback icon of a picture that failed.

use aba_browser_tests::{Session, View, js_string};
use chromiumoxide::cdp::browser_protocol::page::AddScriptToEvaluateOnNewDocumentParams;

const EN: View = View::phone().lang("en");
const SMALL: View = View::small_phone().lang("en");

fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

// ---- the pages are clean ----------------------------------------------------------------------

#[test]
fn the_browse_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    for page in [
        "/widgets/browse",
        "/widgets/scroll-more",
        "/widgets/scroll-more-short",
        "/flows/sheet-pager",
    ] {
        s.check_page(page);
    }
}

// ---- icon chips -------------------------------------------------------------------------------

#[test]
fn icon_only_chips_toggle_by_click_and_space_and_are_named() {
    let mut s = Session::new();
    s.open("/widgets/browse", EN);
    let state = "chips-icons-only";
    let on = at(state, "p[data-on]");
    assert_eq!(s.attr(&on, "data-on").as_deref(), Some("quick"));
    // A click on the chip turns it on (the input covers the pill), a second one off.
    let veg = at(state, "input[value=veg]");
    s.click(&veg);
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.on === 'quick,veg'",
            js_string(&on)
        ),
        2000,
    );
    s.click(&veg);
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.on === 'quick'",
            js_string(&on)
        ),
        2000,
    );
    // Space on the focused chip.
    let fav = at(state, "input[value=fav]");
    s.focus(&fav);
    s.press(" ");
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.on === 'quick,fav'",
            js_string(&on)
        ),
        2000,
    );
    s.press(" ");
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.on === 'quick'",
            js_string(&on)
        ),
        2000,
    );
    // The accessibility tree: a checkbox named by the hidden text, with its state.
    let quick = s.ax_of(&at(state, "input[value=quick]"));
    assert_eq!(quick.role, "checkbox");
    assert_eq!(quick.name, "Quick");
    assert_eq!(quick.prop("checked"), "true");
    let fav = s.ax_of(&at(state, "input[value=fav]"));
    assert_eq!(fav.name, "Favourites");
    assert_eq!(fav.prop("checked"), "false");
    // The tooltip is the app's text where it gave one, else the chip's text.
    assert_eq!(
        s.attr(&at(state, "input[value=quick]"), "title").as_deref(),
        Some("Under 30 minutes")
    );
    assert_eq!(
        s.attr(&at(state, "input[value=veg]"), "title").as_deref(),
        Some("Vegetarian")
    );
    // The text is hidden to the eye: the chip shows the icon only.
    assert!(s.eval::<bool>(&format!(
        "(() => {{ const t = document.querySelector({}); const r = t.getBoundingClientRect(); \
         const c = getComputedStyle(t); return r.width <= 1 && r.height <= 1 && c.position === 'absolute'; }})()",
        js_string(&at(state, ".chip.icon-only .sr-only"))
    )));
    s.screenshot("chips-icons-only-390-en");
    s.assert_clean();
}

#[test]
fn icon_only_chips_are_44_px_squares_and_filled_when_on() {
    let mut s = Session::new();
    for view in [EN, SMALL] {
        s.open("/widgets/browse", view);
        let boxes: Vec<Vec<f64>> = s.eval(&format!(
            "[...document.querySelectorAll({})].map(e => {{ const r = e.getBoundingClientRect(); return [r.width, r.height]; }})",
            js_string(&at("chips-icons-only-many", "label.chip.icon-only"))
        ));
        assert_eq!(boxes.len(), 12);
        for b in &boxes {
            assert!(
                (b[0] - 44.0).abs() < 0.6 && (b[1] - 44.0).abs() < 0.6,
                "{b:?} at {}",
                view.width
            );
        }
        s.assert_no_overflow();
    }
    // An option that is on is filled (a different background from one that is off) and has no
    // check mark squeezed in.
    s.open("/widgets/browse", EN);
    let bg = |sel: &str| -> String {
        s.eval(&format!(
            "getComputedStyle(document.querySelector({})).backgroundColor",
            js_string(sel)
        ))
    };
    let on = bg(&at(
        "chips-icons-only",
        "label.chip:has(input[value=quick])",
    ));
    let off = bg(&at("chips-icons-only", "label.chip:has(input[value=veg])"));
    assert_ne!(on, off, "on and off look the same");
    let mark: String = s.eval(&format!(
        "getComputedStyle(document.querySelector({}), '::before').display",
        js_string(&at(
            "chips-icons-only",
            "label.chip:has(input[value=quick])"
        ))
    ));
    assert_eq!(mark, "none");
    // The chips with their text keep the text and the icon, 18 px, before it.
    assert!(s.eval::<bool>(&format!(
        "(() => {{ const l = document.querySelector({}); const i = l.querySelector('.icon'); \
         const t = l.querySelector('span'); return i.getBoundingClientRect().right <= t.getBoundingClientRect().left \
         && i.getBoundingClientRect().width === 18 && getComputedStyle(t).position !== 'absolute'; }})()",
        js_string(&at("chips-icons", "label.chip"))
    )));
}

// ---- the picture's fallback icon --------------------------------------------------------------

#[test]
fn a_failed_picture_shows_the_icon_the_app_named() {
    let mut s = Session::new();
    s.open("/widgets/browse", EN);
    let frames = at("image-fallback-icon", ".img-fallback");
    s.wait_until(
        &format!(
            "document.querySelectorAll({}).length === 2",
            js_string(&frames)
        ),
        3000,
    );
    // The first names the leaf, the second keeps the default image icon: the drawings differ.
    let drawn: Vec<String> = s.eval(&format!(
        "[...document.querySelectorAll({})].map(f => f.querySelector('svg').innerHTML)",
        js_string(&frames)
    ));
    assert_ne!(drawn[0], drawn[1]);
    // Still named like the picture.
    assert_eq!(s.ax_of(&format!("{frames}[aria-label=Leek]")).role, "image");
    s.assert_ax("image", "Leek");
    s.assert_clean();
}

// ---- ScrollMore -------------------------------------------------------------------------------

const DEMO: &str = "#scroll-demo";

fn demo(s: &Session, name: &str) -> String {
    s.attr(DEMO, name).unwrap_or_default()
}

fn calls(s: &Session) -> u32 {
    demo(s, "data-calls").parse().expect("a count")
}

/// Scrolls so that the end marker (the ScrollMore element) is `gap` px below the window's
/// bottom edge (negative: that far inside it).
fn scroll_end_to(s: &Session, gap: i32) {
    s.eval_json(&format!(
        "(() => {{ const e = document.querySelector('.scroll-more'); \
         window.scrollTo(0, window.scrollY + e.getBoundingClientRect().top - window.innerHeight - ({gap})); }})()"
    ));
}

#[test]
fn scroll_more_asks_once_per_approach_and_never_while_busy() {
    let mut s = Session::new();
    s.open("/widgets/scroll-more", EN);
    s.wait_for(".scroll-more", 3000);
    // Out of range at first: 2000 px of rows, the margin is 800 px.
    s.sleep_ms(300);
    assert_eq!(calls(&s), 0);
    scroll_end_to(&s, 1200);
    s.sleep_ms(300);
    assert_eq!(calls(&s), 0, "outside the margin");
    // Within the margin: one call.
    scroll_end_to(&s, 500);
    s.wait_until(
        &format!("document.querySelector('{DEMO}').dataset.calls === '1'"),
        3000,
    );
    // While the load runs (400 ms), leaving the range and coming back asks nothing.
    assert_eq!(demo(&s, "data-busy"), "true");
    assert_eq!(
        s.attr(".scroll-more-btn", "aria-busy").as_deref(),
        Some("true")
    );
    scroll_end_to(&s, 1500);
    s.sleep_ms(80);
    scroll_end_to(&s, 300);
    s.sleep_ms(80);
    assert_eq!(calls(&s), 1, "never while busy");
    // The load ends: 20 more rows, the end is out of range again.
    s.wait_until(
        &format!("document.querySelector('{DEMO}').dataset.rows === '40'"),
        3000,
    );
    s.wait_until(
        &format!("document.querySelector('{DEMO}').dataset.busy === 'false'"),
        3000,
    );
    s.sleep_ms(300);
    assert_eq!(calls(&s), 1, "the end of the longer list is out of range");
    // The next approach asks once more.
    scroll_end_to(&s, 400);
    s.wait_until(
        &format!("document.querySelector('{DEMO}').dataset.calls === '2'"),
        3000,
    );
    s.sleep_ms(300);
    assert_eq!(calls(&s), 2, "once per approach");
    s.screenshot("scroll-more-390-en");
    s.assert_clean();
}

#[test]
fn scroll_more_shows_nothing_once_everything_is_loaded() {
    let mut s = Session::new();
    s.open("/widgets/scroll-more", EN);
    s.wait_for(".scroll-more", 3000);
    // 20 rows per page up to 100: four asks.
    for n in 1..=4 {
        scroll_end_to(&s, 300);
        s.wait_until(
            &format!(
                "document.querySelector('{DEMO}').dataset.rows === '{}' && document.querySelector('{DEMO}').dataset.busy === 'false'",
                20 + 20 * n
            ),
            4000,
        );
        s.sleep_ms(100);
    }
    s.wait_until(
        &format!("document.querySelector('{DEMO}').dataset.done === 'true'"),
        3000,
    );
    assert!(!s.exists(".scroll-more"), "nothing renders after done");
    assert_eq!(calls(&s), 4);
    // Nothing more is asked at the bottom.
    s.eval_json("window.scrollTo(0, document.body.scrollHeight)");
    s.sleep_ms(500);
    assert_eq!(calls(&s), 4);
    s.assert_clean();
}

#[test]
fn the_button_works_by_hand_and_by_key_and_is_named() {
    let mut s = Session::new();
    s.open("/widgets/scroll-more", EN);
    s.wait_for(".scroll-more-btn", 3000);
    let button = s.ax_of(".scroll-more-btn");
    assert_eq!(button.role, "button");
    assert_eq!(button.name, "Load more");
    // By key: Enter on the focused button.
    s.focus(".scroll-more-btn");
    s.press("Enter");
    s.wait_until(
        &format!("document.querySelector('{DEMO}').dataset.calls === '1'"),
        3000,
    );
    // While it loads the button says so, keeps the focus, and a second press asks nothing.
    assert_eq!(s.text(".scroll-more-btn"), "Loading …");
    assert_eq!(
        s.attr(".scroll-more-btn", "aria-disabled").as_deref(),
        Some("true")
    );
    assert_eq!(s.focused().class, "btn ghost scroll-more-btn");
    s.press("Enter");
    s.sleep_ms(100);
    assert_eq!(calls(&s), 1);
    s.wait_until(
        &format!("document.querySelector('{DEMO}').dataset.rows === '40'"),
        3000,
    );
    assert_eq!(s.text(".scroll-more-btn"), "Load more");
    // By a click.
    s.click(".scroll-more-btn");
    s.wait_until(
        &format!("document.querySelector('{DEMO}').dataset.rows === '60'"),
        3000,
    );
    assert_eq!(calls(&s), 2);
    // German text.
    s.open("/widgets/scroll-more", View::phone());
    s.wait_for(".scroll-more-btn", 3000);
    assert_eq!(s.text(".scroll-more-btn"), "Mehr laden");
    s.assert_clean();
}

#[test]
fn without_an_observer_the_button_still_loads() {
    let mut s = Session::new();
    // The observer is gone before the page's own code runs.
    s.block_on(
        s.page()
            .execute(AddScriptToEvaluateOnNewDocumentParams::new(
                "delete window.IntersectionObserver;",
            )),
    )
    .expect("the stub");
    s.open("/widgets/scroll-more", EN);
    assert!(s.eval::<bool>("typeof window.IntersectionObserver === 'undefined'"));
    s.wait_for(".scroll-more-btn", 3000);
    // Scrolling to the end asks nothing by itself.
    scroll_end_to(&s, -100);
    s.sleep_ms(500);
    assert_eq!(calls(&s), 0);
    s.click(".scroll-more-btn");
    s.wait_until(
        &format!("document.querySelector('{DEMO}').dataset.rows === '40'"),
        3000,
    );
    assert_eq!(calls(&s), 1);
    s.assert_clean();
}

#[test]
fn a_page_too_short_to_fill_the_screen_asks_again_until_it_does() {
    let mut s = Session::new();
    s.open("/widgets/scroll-more-short", EN);
    s.wait_for(".scroll-more", 3000);
    // 3 rows of 40 px per page: many asks, one after the other, until the end is out of range.
    s.wait_until(
        &format!("+document.querySelector('{DEMO}').dataset.calls >= 3"),
        6000,
    );
    let mut last = calls(&s);
    let mut stable = 0;
    for _ in 0..80 {
        s.sleep_ms(150);
        let now = calls(&s);
        stable = if now == last { stable + 1 } else { 0 };
        last = now;
        if stable >= 6 && demo(&s, "data-busy") == "false" {
            break;
        }
    }
    assert!(last >= 3, "{last}");
    assert_ne!(
        demo(&s, "data-done"),
        "true",
        "it stops once the end is out of range, before everything is loaded"
    );
    let gap: f64 = s.eval(
        "document.querySelector('.scroll-more').getBoundingClientRect().top - window.innerHeight",
    );
    assert!(gap > 700.0, "the end is {gap} px below the window");
    s.assert_clean();
}

// ---- the sheet's pager ------------------------------------------------------------------------

const DIALOG: &str = "dialog.sheet[open]";

fn index(s: &Session) -> usize {
    s.attr("[data-index]", "data-index")
        .unwrap()
        .parse()
        .expect("an index")
}

fn steps(s: &Session) -> usize {
    s.attr("[data-steps]", "data-steps")
        .unwrap()
        .parse()
        .expect("a count")
}

fn title(s: &Session) -> String {
    s.text(&format!("{DIALOG} h2"))
}

fn open_pager(s: &mut Session, view: View) {
    s.open("/flows/sheet-pager", view);
    s.click("[data-open=pager]");
    s.wait_for(DIALOG, 2000);
}

/// A synthetic touch swipe on the element at `selector`: pressed at (`x0`, `y0`) in the window,
/// let go `dx`, `dy` px away `ms` ms later. `kind` is the pointer type.
fn swipe_on(s: &Session, selector: &str, dx: f64, dy: f64, ms: u64, kind: &str) {
    let target = format!("document.querySelector({})", js_string(selector));
    s.eval_json(&format!(
        "(() => {{ const t = {target}; const r = t.getBoundingClientRect(); \
         window.__swipe = {{ t, x: r.left + 20, y: r.top + r.height / 2 }}; \
         t.dispatchEvent(new PointerEvent('pointerdown', {{ bubbles: true, pointerType: {kind}, isPrimary: true, clientX: window.__swipe.x, clientY: window.__swipe.y }})); }})()",
        kind = js_string(kind)
    ));
    s.sleep_ms(ms);
    s.eval_json(&format!(
        "(() => {{ const w = window.__swipe; w.t.dispatchEvent(new PointerEvent('pointerup', {{ bubbles: true, pointerType: {kind}, isPrimary: true, clientX: w.x + ({dx}), clientY: w.y + ({dy}) }})); }})()",
        kind = js_string(kind)
    ));
    s.sleep_ms(60);
}

#[test]
fn the_pager_steps_by_the_arrows_and_announces_the_item() {
    let mut s = Session::new();
    open_pager(&mut s, EN);
    assert_eq!(title(&s), "Leek");
    assert_eq!(s.text(&format!("{DIALOG} .sheet-position")), "1 of 6");
    let prev = format!("{DIALOG} .sheet-pager .icon-btn:first-child");
    let next = format!("{DIALOG} .sheet-pager .icon-btn:last-child");
    // Named, and the first item has no previous one.
    assert_eq!(s.ax_of(&prev).name, "Previous");
    assert_eq!(s.ax_of(&next).name, "Next");
    assert_eq!(s.attr(&prev, "aria-disabled").as_deref(), Some("true"));
    s.click(&prev);
    s.sleep_ms(100);
    assert_eq!(index(&s), 0);
    assert_eq!(steps(&s), 0);
    // Both arrows are 44 px targets.
    assert!(s.eval::<bool>(&format!(
        "[...document.querySelectorAll({})].every(b => {{ const r = b.getBoundingClientRect(); return r.width >= 44 && r.height >= 44; }})",
        js_string(&format!("{DIALOG} .sheet-pager .icon-btn"))
    )));
    // Next: the app's callback ran, the title and the live region follow, and the content slides.
    s.click(&next);
    s.wait_until(
        "document.querySelector('[data-index]').dataset.index === '1'",
        2000,
    );
    assert_eq!(title(&s), "Carrot");
    assert_eq!(s.text(&format!("{DIALOG} .sheet-position")), "2 of 6");
    assert_eq!(s.text(&format!("{DIALOG} [role=status]")), "Carrot, 2 of 6");
    assert_eq!(
        s.eval::<String>(&format!(
            "document.querySelector({}).className",
            js_string(&format!("{DIALOG} .sheet-body"))
        )),
        "sheet-body slide-next"
    );
    assert_eq!(
        s.eval::<String>(&format!(
            "getComputedStyle(document.querySelector({})).animationName",
            js_string(&format!("{DIALOG} .sheet-body"))
        )),
        "aba-slide-next"
    );
    // The slide is over after 150 ms and the class goes.
    s.wait_until(
        &format!(
            "document.querySelector({}).className === 'sheet-body'",
            js_string(&format!("{DIALOG} .sheet-body"))
        ),
        1500,
    );
    assert_eq!(s.attr(&prev, "aria-disabled"), None);
    // The dialog is named by its title, which changed with the item.
    assert_eq!(s.ax_of(DIALOG).name, "Carrot");
    s.screenshot("sheet-pager-390-en");
    s.assert_no_overflow();
    s.assert_clean();
}

#[test]
fn the_pager_steps_by_the_arrow_keys_and_stops_at_the_ends() {
    let mut s = Session::new();
    open_pager(&mut s, EN);
    // The focus is on the close button; the keys step.
    s.press("ArrowRight");
    s.wait_until(
        "document.querySelector('[data-index]').dataset.index === '1'",
        2000,
    );
    s.press("ArrowRight");
    s.wait_until(
        "document.querySelector('[data-index]').dataset.index === '2'",
        2000,
    );
    s.press("ArrowLeft");
    s.wait_until(
        "document.querySelector('[data-index]').dataset.index === '1'",
        2000,
    );
    // Shift or Control with an arrow is not a step.
    s.press("Shift+ArrowRight");
    s.press("Control+ArrowRight");
    s.sleep_ms(100);
    assert_eq!(index(&s), 1);
    for _ in 0..8 {
        s.press("ArrowRight");
        s.sleep_ms(30);
    }
    assert_eq!(index(&s), 5);
    assert_eq!(title(&s), "Garlic");
    let count = steps(&s);
    s.press("ArrowRight");
    s.sleep_ms(100);
    assert_eq!(steps(&s), count, "no step past the last item");
    assert_eq!(
        s.attr(
            &format!("{DIALOG} .sheet-pager .icon-btn:last-child"),
            "aria-disabled"
        )
        .as_deref(),
        Some("true")
    );
    // The focus on a disabled-looking arrow is kept (no loss to the page).
    s.focus(&format!("{DIALOG} .sheet-pager .icon-btn:last-child"));
    s.press("Enter");
    s.sleep_ms(100);
    assert_eq!(index(&s), 5);
    assert_eq!(s.focused().tag, "button");
    s.assert_clean();
}

#[test]
fn the_arrow_keys_belong_to_a_field_a_radio_group_and_a_slider() {
    let mut s = Session::new();
    open_pager(&mut s, EN);
    // A text field.
    s.focus("#pager-text");
    s.type_text("abc");
    s.press("ArrowLeft");
    s.press("ArrowRight");
    s.sleep_ms(100);
    assert_eq!(index(&s), 0, "the field uses the arrows");
    // A radio group: the arrow moves the choice.
    s.focus("input[type=radio][value=a]");
    s.press("ArrowRight");
    s.sleep_ms(100);
    assert!(s.eval::<bool>("document.querySelector('input[type=radio][value=b]').checked"));
    assert_eq!(index(&s), 0, "the radio group uses the arrows");
    // A range input.
    s.focus("#pager-range");
    s.press("ArrowRight");
    s.sleep_ms(100);
    assert_eq!(index(&s), 0, "the slider uses the arrows");
    assert_ne!(
        s.eval::<String>("document.querySelector('#pager-range').value"),
        "5"
    );
    // Back on a plain button the arrows step again.
    s.focus(&format!("{DIALOG} .sheet-pager .icon-btn:last-child"));
    s.press("ArrowRight");
    s.wait_until(
        "document.querySelector('[data-index]').dataset.index === '1'",
        2000,
    );
    s.assert_clean();
}

#[test]
fn a_swipe_steps_but_a_vertical_drag_a_short_one_and_a_mouse_do_not() {
    let mut s = Session::new();
    open_pager(&mut s, EN);
    let plain = "#pager-plain";
    // To the left: the next item. To the right: back.
    swipe_on(&s, plain, -120.0, 8.0, 50, "touch");
    assert_eq!(index(&s), 1, "swipe left");
    swipe_on(&s, plain, 120.0, -8.0, 50, "pen");
    assert_eq!(index(&s), 0, "swipe right");
    let count = steps(&s);
    // A vertical drag, a short swipe, a diagonal one, a slow one, and a mouse drag: none.
    swipe_on(&s, plain, -20.0, 160.0, 50, "touch");
    swipe_on(&s, plain, -40.0, 0.0, 50, "touch");
    swipe_on(&s, plain, -100.0, 90.0, 50, "touch");
    swipe_on(&s, plain, -120.0, 0.0, 700, "touch");
    swipe_on(&s, plain, -120.0, 0.0, 50, "mouse");
    assert_eq!(steps(&s), count);
    assert_eq!(index(&s), 0);
    // A press that starts in a range input or in something that scrolls sideways is theirs.
    swipe_on(&s, "#pager-range", -120.0, 0.0, 50, "touch");
    swipe_on(&s, "#pager-scroll", -120.0, 0.0, 50, "touch");
    swipe_on(&s, "#pager-scroll .demo-wide", -120.0, 0.0, 50, "touch");
    assert_eq!(steps(&s), count);
    // The body leaves vertical scrolling and zoom to the browser, and takes the sideways moves.
    assert_eq!(
        s.eval::<String>(&format!(
            "getComputedStyle(document.querySelector({})).touchAction",
            js_string(&format!("{DIALOG} .sheet-body"))
        )),
        "pan-y pinch-zoom"
    );
    // No swipe past the ends: right from the first item does nothing.
    swipe_on(&s, plain, 120.0, 0.0, 50, "touch");
    assert_eq!(index(&s), 0);
    assert_eq!(steps(&s), count);
    s.assert_clean();
}

#[test]
fn the_slide_is_off_under_reduced_motion() {
    let mut s = Session::new();
    s.reduced_motion(true);
    open_pager(&mut s, EN);
    s.press("ArrowRight");
    s.wait_until(
        "document.querySelector('[data-index]').dataset.index === '1'",
        2000,
    );
    assert_eq!(
        s.eval::<String>(&format!(
            "getComputedStyle(document.querySelector({})).animationName",
            js_string(&format!("{DIALOG} .sheet-body"))
        )),
        "none"
    );
    // Still stepped, still announced.
    assert_eq!(title(&s), "Carrot");
    s.assert_clean();
}

#[test]
fn the_pager_fits_a_small_phone_and_a_desktop_and_speaks_german() {
    let mut s = Session::new();
    for view in [SMALL, EN, View::desktop().lang("en")] {
        open_pager(&mut s, view);
        s.press("ArrowRight");
        s.wait_until(
            "document.querySelector('[data-index]').dataset.index === '1'",
            2000,
        );
        s.assert_no_overflow();
        // Everything of the header stays inside the dialog.
        assert!(
            s.eval::<bool>(&format!(
                "(() => {{ const d = document.querySelector({}).getBoundingClientRect(); \
                 return [...document.querySelectorAll({})].every(e => {{ const r = e.getBoundingClientRect(); \
                 return r.left >= d.left - 0.5 && r.right <= d.right + 0.5; }}); }})()",
                js_string(DIALOG),
                js_string(&format!("{DIALOG} .sheet-head > *"))
            )),
            "header overflows at {}",
            view.width
        );
        s.screenshot(&format!("sheet-pager-{}", view.slug()));
    }
    s.open("/flows/sheet-pager", View::phone());
    s.click("[data-open=pager]");
    s.wait_for(DIALOG, 2000);
    s.assert_ax("button", "Vorheriger");
    s.assert_ax("button", "Nächster");
    s.assert_clean();
}

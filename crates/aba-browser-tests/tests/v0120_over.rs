//! 0.12.0: the notice over everything, in headless Chrome under the production CSP. The Leptos page
//! is `/widgets/notice-over` (`pages/v0120_over.rs`), the maud twin stands on `/maud/v0120-over`.

use aba_browser_tests::{Session, View, js_string};
use chromiumoxide::cdp::browser_protocol::input::{
    DispatchMouseEventParams, DispatchMouseEventType,
};

const PAGE: &str = "/widgets/notice-over";
const EN: View = View::phone().lang("en");
const LAYER: &str = ".over-layer";
const NOTICE: &str = ".over-layer > .notice.error";

/// A press by script on a control of the page: what the app does while a modal dialog covers it.
fn page_click(s: &Session, id: &str) {
    let _: bool = s.eval(&format!(
        "(document.getElementById({}).click(), true)",
        js_string(id)
    ));
}

/// Shows the first notice and waits until it stands in the layer.
fn show(s: &Session) {
    page_click(s, "over-first");
    s.wait_for(NOTICE, 2000);
}

fn truth(s: &Session, expression: &str) -> bool {
    s.eval(expression)
}

/// The topmost element in the middle of the notice is the notice, and it lies in the element
/// `host`, as its last child.
fn on_top(s: &Session, host: &str) {
    // A dialog that Escape closed tells the page a moment later.
    s.wait_until(
        &format!(
            "document.querySelector({}).lastElementChild === document.querySelector({})",
            js_string(host),
            js_string(LAYER)
        ),
        1000,
    );
    let cover: Option<String> = s.eval(&format!(
        "(() => {{ const n = document.querySelector({}); const r = n.getBoundingClientRect(); \
         const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2); \
         return n.contains(hit) ? null : (hit ? hit.outerHTML.slice(0, 200) : 'outside the window') \
           + JSON.stringify(r); }})()",
        js_string(NOTICE)
    ));
    assert_eq!(cover, None, "something covers the notice in {host}");
    assert_eq!(s.count(LAYER), 1);
}

/// A real click on the notice's button runs its callback once, and a screen reader has the button.
fn press_works(s: &Session) {
    s.assert_ax("button", "Seen");
    let before: u32 = s.eval("+document.getElementById('over-seen').textContent");
    s.click("#over-press");
    s.wait_until(
        &format!(
            "+document.getElementById('over-seen').textContent === {}",
            before + 1
        ),
        2000,
    );
    s.sleep_ms(80);
    assert_eq!(
        s.eval::<u32>("+document.getElementById('over-seen').textContent"),
        before + 1
    );
}

/// The open sheet with this heading, as a selector.
fn open_sheets(s: &Session, n: usize) {
    s.wait_until(
        &format!("document.querySelectorAll('dialog.sheet[open]').length === {n}"),
        3000,
    );
}

/// Marks the two sheets so a selector can name them: `#sheet-upper` and `#sheet-lower`.
fn name_sheets(s: &Session) {
    let _: bool = s.eval(
        "(() => { const [u, l] = document.querySelectorAll('dialog.sheet'); \
         u.id = 'sheet-upper'; l.id = 'sheet-lower'; return true; })()",
    );
}

// ---- the pages are clean ----------------------------------------------------------------------

#[test]
fn the_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page(PAGE);
    for view in View::all() {
        s.open(PAGE, view);
        show(&s);
        page_click(&s, "over-second");
        page_click(&s, "over-lower");
        open_sheets(&s, 1);
        s.assert_no_overflow();
        s.assert_clean();
        s.screenshot(&format!("over-sheet-{}", view.slug()));
        s.open_page("/maud/v0120-over", view);
        s.assert_clean();
        s.assert_no_overflow();
        s.screenshot(&format!("maud-over-{}", view.slug()));
    }
}

#[test]
fn the_server_notice_lies_over_the_page() {
    let mut s = Session::new();
    s.open_page("/maud/v0120-over", EN);
    assert_eq!(s.attr(LAYER, "popover"), None);
    let place: String = s.eval("getComputedStyle(document.querySelector('.over-layer')).position");
    assert_eq!(place, "fixed");
    assert!(truth(
        &s,
        "(() => { const n = document.querySelector('.over-layer > .notice'); const r = n.getBoundingClientRect(); \
         return r.top === 8 && n.contains(document.elementFromPoint(r.left + 9, r.top + 9)); })()"
    ));
    assert_eq!(s.ax_of(".over-layer > .notice").role, "alert");
}

// ---- over the page ----------------------------------------------------------------------------

/// Reads the boxes of the page's own elements at every frame.
const WATCH: &str = "(() => { const w = window.__watch = { seen: new Set(), on: true }; \
    const read = () => { if (!w.on) return; \
      w.seen.add(JSON.stringify([...document.querySelectorAll('.gallery-state > *, .gallery-state .btn, #over-below')] \
        .filter(e => !e.closest('.over-layer, [hidden]')).map(e => { const r = e.getBoundingClientRect(); \
        return [r.left, r.top, r.width, r.height].map(n => Math.round(n * 10)); }))); \
      requestAnimationFrame(read); }; read(); return true; })()";

#[test]
fn over_the_page_nothing_moves_and_the_focus_stays() {
    let mut s = Session::new();
    for view in [View::small_phone().lang("en"), View::desktop().lang("en")] {
        s.open(PAGE, view);
        s.focus("#over-words");
        let _: bool = s.eval(WATCH);
        s.sleep_ms(120);
        show(&s);
        s.sleep_ms(200);
        assert_eq!(s.focused().id, "over-words");
        page_click(&s, "over-second");
        s.sleep_ms(200);
        page_click(&s, "over-first");
        page_click(&s, "over-second");
        s.wait_until("!document.querySelector('.over-layer')", 2000);
        s.sleep_ms(120);
        assert_eq!(s.focused().id, "over-words");
        let layouts: usize =
            s.eval("(() => { window.__watch.on = false; return window.__watch.seen.size; })()");
        assert_eq!(layouts, 1, "the page moved at {}", view.width);
        s.assert_clean();
    }
}

#[test]
fn a_press_beside_the_notice_goes_to_the_page_and_one_on_it_does_not() {
    let mut s = Session::new();
    s.open(PAGE, View::desktop().lang("en"));
    show(&s);
    on_top(&s, "body");
    press_works(&s);
    let beside: bool = s.eval(
        "(() => { const r = document.querySelector('.over-layer > .notice').getBoundingClientRect(); \
         return !document.elementFromPoint(r.left - 20, r.top + 20).closest('.over-layer') \
           && !document.elementFromPoint(r.left + 20, r.bottom + 20).closest('.over-layer'); })()",
    );
    assert!(beside, "the layer takes presses beside the notice");
    // The page's own button takes one while the notice stands.
    s.click("#over-words");
    s.wait_until(
        "document.querySelector('.over-layer .notice-title').textContent === 'Take cover, call 1'",
        2000,
    );
    s.assert_clean();
}

#[test]
fn several_stand_below_each_other_and_one_can_go() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    page_click(&s, "over-second");
    s.wait_for(".over-layer > .notice.ok", 2000);
    // Written under `.legible`: the layer has the look too. It does not fold away.
    assert!(truth(
        &s,
        "document.querySelector('.over-layer').classList.contains('legible')"
    ));
    assert!(!s.exists(".over-layer .flash"));
    show(&s);
    assert!(truth(
        &s,
        "(() => { const [a, b] = [...document.querySelectorAll('.over-layer > .notice')].map(n => n.getBoundingClientRect()); \
         return b.top === a.bottom + 8; })()"
    ));
    assert!(s.exists(".over-layer > .notice.ok + .notice.error"));
    s.screenshot("two-notices");
    page_click(&s, "over-second");
    s.wait_until("!document.querySelector('.over-layer > .notice.ok')", 2000);
    assert!(!truth(
        &s,
        "document.querySelector('.over-layer').classList.contains('legible')"
    ));
    on_top(&s, "body");
    press_works(&s);
    page_click(&s, "over-first");
    s.wait_until("!document.querySelector('.over-layer')", 2000);
    // Set and unset within one tick: nothing is left behind.
    page_click(&s, "over-blink");
    s.sleep_ms(300);
    assert_eq!(s.count(".over-layer"), 0);
    assert_eq!(s.count(".notice.over"), 0);
    show(&s);
    press_works(&s);
    s.assert_clean();
}

// ---- over sheets ------------------------------------------------------------------------------

#[test]
fn it_lies_over_every_open_sheet_and_can_be_pressed_there() {
    let mut s = Session::new();
    for view in [EN, View::desktop().lang("en")] {
        s.open(PAGE, view);
        name_sheets(&s);
        show(&s);
        on_top(&s, "body");
        // The notice first, the sheet later.
        page_click(&s, "over-lower");
        open_sheets(&s, 1);
        on_top(&s, "#sheet-lower");
        press_works(&s);
        // A second one, written before the first: the last opened one is on top.
        page_click(&s, "over-upper");
        open_sheets(&s, 2);
        on_top(&s, "#sheet-upper");
        press_works(&s);
        s.screenshot(&format!("over-two-sheets-{}", view.width));
        // The words follow after the moves.
        page_click(&s, "over-words");
        s.wait_until(
            "document.querySelector('.over-layer .notice-title').textContent === 'Take cover, call 1'",
            2000,
        );
        s.focus("#sheet-upper .icon-btn");
        s.press("Escape");
        open_sheets(&s, 1);
        on_top(&s, "#sheet-lower");
        press_works(&s);
        s.focus("#sheet-lower .icon-btn");
        s.press("Escape");
        open_sheets(&s, 0);
        on_top(&s, "body");
        press_works(&s);
        // The sheet first, the notice later; it goes by its own button.
        page_click(&s, "over-first");
        page_click(&s, "over-lower");
        open_sheets(&s, 1);
        s.wait_until("!document.querySelector('.over-layer')", 2000);
        show(&s);
        on_top(&s, "#sheet-lower");
        press_works(&s);
        s.click("#over-close");
        s.wait_until("!document.querySelector('.over-layer')", 2000);
        open_sheets(&s, 1);
        s.assert_clean();
    }
}

#[test]
fn a_sheet_that_goes_with_its_view_gives_the_notice_back() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    name_sheets(&s);
    show(&s);
    page_click(&s, "over-lower");
    open_sheets(&s, 1);
    page_click(&s, "over-upper");
    open_sheets(&s, 2);
    on_top(&s, "#sheet-upper");
    page_click(&s, "over-leave");
    s.wait_until("!document.querySelector('dialog.sheet')", 2000);
    s.wait_for(NOTICE, 2000);
    on_top(&s, "body");
    press_works(&s);
    s.assert_clean();
}

#[test]
fn a_sheet_that_is_held_open_and_shown_again_does_not_cover_it() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    name_sheets(&s);
    show(&s);
    page_click(&s, "over-upper");
    open_sheets(&s, 1);
    page_click(&s, "over-hold");
    // The browser closes it all the same (its own close request on a phone): the sheet comes back.
    let _: bool = s.eval(
        "(() => { const d = document.getElementById('sheet-upper'); window.__closed = 0; \
         d.addEventListener('close', () => window.__closed++); d.close(); return true; })()",
    );
    s.wait_until("window.__closed === 1", 2000);
    open_sheets(&s, 1);
    on_top(&s, "#sheet-upper");
    press_works(&s);
    s.assert_clean();
}

#[test]
fn escape_and_the_backdrop_still_close_the_sheet_and_a_press_on_the_text_does_not() {
    let mut s = Session::new();
    s.open(PAGE, View::desktop().lang("en"));
    for way in ["Escape", "backdrop"] {
        s.click("#over-lower");
        open_sheets(&s, 1);
        show(&s);
        s.click(".over-layer .notice-title");
        s.click(".over-layer .notice-body p:last-child");
        s.sleep_ms(150);
        open_sheets(&s, 1);
        if way == "Escape" {
            s.press("Escape");
        } else {
            // Beside the sheet and beside the notice.
            s.mouse_button("left", (20.0, 600.0), true);
            s.mouse_button("left", (20.0, 600.0), false);
        }
        open_sheets(&s, 0);
        s.wait_until("document.activeElement.id === 'over-lower'", 2000);
        on_top(&s, "body");
        page_click(&s, "over-first");
        s.wait_until("!document.querySelector('.over-layer')", 2000);
    }
    s.assert_clean();
}

#[test]
fn its_buttons_are_the_last_stops_of_the_open_sheet() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    s.click("#over-lower");
    open_sheets(&s, 1);
    s.wait_until("document.activeElement.closest('dialog') !== null", 2000);
    show(&s);
    assert!(
        !truth(&s, "!!document.activeElement.closest('.over-layer')"),
        "it took the focus"
    );
    s.focus("#over-upper-inside");
    s.press("Tab");
    assert_eq!(s.focused().id, "over-press");
    s.press("Tab");
    assert_eq!(s.focused().id, "over-close");
    // It goes with the focus in it: back to where the focus came from.
    s.press("Enter");
    s.wait_until("!document.querySelector('.over-layer')", 2000);
    s.wait_until("document.activeElement.id === 'over-upper-inside'", 2000);
    open_sheets(&s, 1);
    s.assert_clean();
}

#[test]
fn when_it_goes_the_focus_returns_to_where_it_came_from() {
    let mut s = Session::new();
    s.open(PAGE, View::desktop().lang("en"));
    s.focus("#over-words");
    show(&s);
    s.click("#over-press");
    assert_eq!(s.focused().id, "over-press");
    s.click("#over-close");
    s.wait_until("!document.querySelector('.over-layer')", 2000);
    s.wait_until("document.activeElement.id === 'over-words'", 2000);
    // Without the focus in it, it takes none away.
    show(&s);
    s.focus("#over-second");
    page_click(&s, "over-first");
    s.wait_until("!document.querySelector('.over-layer')", 2000);
    s.sleep_ms(100);
    assert_eq!(s.focused().id, "over-second");
    s.assert_clean();
}

// ---- what is said -----------------------------------------------------------------------------

/// Records every text a live region of the layer gets, from before the page starts.
const EARS: &str = "window.__said = []; new MutationObserver(list => { for (const m of list) { \
    const t = m.target.nodeType === 3 ? m.target.parentElement : m.target; \
    if (t && t.matches && t.matches('.over-layer > [role]') && t.textContent) \
      window.__said.push(t.getAttribute('role') + ': ' + t.textContent); } }) \
    .observe(document, { subtree: true, childList: true, characterData: true });";

fn said(s: &Session) -> Vec<String> {
    s.eval("window.__said")
}

#[test]
fn it_is_said_once_while_a_sheet_opens_and_closes() {
    let mut s = Session::new();
    s.add_init_script(EARS);
    s.open(PAGE, EN);
    name_sheets(&s);
    let sentence = "alert: Take cover. The gate is falling.";
    show(&s);
    assert_eq!(s.attr(NOTICE, "role"), None);
    s.sleep_ms(2000);
    assert_eq!(said(&s), [sentence]);
    page_click(&s, "over-lower");
    open_sheets(&s, 1);
    on_top(&s, "#sheet-lower");
    s.sleep_ms(1000);
    s.press("Escape");
    open_sheets(&s, 0);
    s.sleep_ms(1000);
    assert_eq!(said(&s), [sentence], "a move says it again");
    // New words are a new sentence.
    page_click(&s, "over-words");
    s.sleep_ms(1000);
    let second = "alert: Take cover, call 1. The gate is falling.";
    assert_eq!(said(&s), [sentence, second]);
    // Another kind has its own region.
    page_click(&s, "over-second");
    s.sleep_ms(1000);
    assert_eq!(said(&s), [sentence, second, "status: The link is back."]);
    // It is taken away after a while, so the same sentence later is new.
    s.wait_until(
        "[...document.querySelectorAll('.over-layer > [role]')].every(r => !r.textContent)",
        9000,
    );
    s.assert_clean();
}

#[test]
fn a_sentence_cut_short_by_a_sheet_is_said_again_in_it() {
    let mut s = Session::new();
    s.add_init_script(EARS);
    s.open(PAGE, EN);
    // By the page itself, so the machine's speed does not count: the sheet opens as soon as the
    // sentence is written.
    let _: bool = s.eval(
        "(() => { const wait = () => { if (window.__said.length) document.getElementById('over-lower').click(); \
         else setTimeout(wait, 10); }; wait(); document.getElementById('over-first').click(); return true; })()",
    );
    open_sheets(&s, 1);
    s.sleep_ms(1200);
    let sentence = "alert: Take cover. The gate is falling.";
    assert_eq!(said(&s), [sentence, sentence]);
    assert!(truth(
        &s,
        "document.querySelector('dialog[open] > .over-layer > [role=alert]').textContent !== ''"
    ));
    s.assert_clean();
}

// ---- over the pictures ------------------------------------------------------------------------

#[test]
fn it_lies_over_the_pictures_full_screen() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    show(&s);
    page_click(&s, "over-pictures");
    s.wait_for("dialog.photos-full[open]", 2000);
    on_top(&s, "dialog.photos-full");
    press_works(&s);
    s.screenshot("over-pictures");
    s.press("Escape");
    s.wait_until("!document.querySelector('dialog.photos-full[open]')", 2000);
    on_top(&s, "body");
    press_works(&s);
    s.assert_clean();
}

#[test]
fn what_goes_full_screen_later_does_not_cover_it() {
    let mut s = Session::new();
    s.open(PAGE, View::desktop().lang("en"));
    show(&s);
    s.eval_json("document.addEventListener('pointerdown', () => document.querySelector('.gallery-state').requestFullscreen(), { once: true })");
    s.click("#over-below");
    s.wait_until("document.fullscreenElement !== null", 3000);
    s.sleep_ms(300);
    // In it: outside of it the browser takes no press.
    on_top(&s, ".gallery-state");
    press_works(&s);
    s.eval_json("document.exitFullscreen()");
    s.wait_until("document.fullscreenElement === null", 3000);
    s.sleep_ms(300);
    on_top(&s, "body");
    press_works(&s);
    // A button of the notice keeps the focus.
    s.focus("#over-press");
    s.eval_json("document.addEventListener('keydown', () => document.querySelector('.gallery-state').requestFullscreen(), { once: true })");
    s.press("f");
    s.wait_until("document.fullscreenElement !== null", 3000);
    s.sleep_ms(300);
    on_top(&s, ".gallery-state");
    assert_eq!(s.focused().id, "over-press");
    s.eval_json("document.exitFullscreen()");
    s.wait_until("document.fullscreenElement === null", 3000);
    s.sleep_ms(300);
    assert_eq!(s.focused().id, "over-press");
    // The whole page full screen: the notice stays in the page.
    s.eval_json("document.addEventListener('pointerdown', () => document.documentElement.requestFullscreen(), { once: true })");
    s.click("#over-below");
    s.wait_until("document.fullscreenElement !== null", 3000);
    s.sleep_ms(300);
    on_top(&s, "body");
    press_works(&s);
    s.assert_clean();
}

// ---- its size ---------------------------------------------------------------------------------

#[test]
fn a_long_notice_scrolls_inside_a_small_window() {
    let mut s = Session::new();
    s.open(PAGE, View::small_phone().lang("en"));
    page_click(&s, "over-lower");
    open_sheets(&s, 1);
    page_click(&s, "over-long");
    s.wait_for(".over-layer > .notice.warn", 2000);
    let fits: Vec<f64> = s.eval(
        "(() => { const n = document.querySelector('.over-layer > .notice.warn'); const r = n.getBoundingClientRect(); \
         return [r.left, r.top, innerWidth - r.right, innerHeight - r.bottom, n.scrollHeight - n.clientHeight, n.scrollWidth - n.clientWidth]; })()",
    );
    assert_eq!(fits[0], 12.0, "{fits:?}");
    assert_eq!(fits[2], 12.0, "{fits:?}");
    assert!(fits[1] >= 8.0 && fits[3] >= 7.9, "{fits:?}");
    assert!(fits[4] > 0.0, "600 large letters do not fit: {fits:?}");
    assert_eq!(fits[5], 0.0, "{fits:?}");
    assert!(
        s.broken_words(".over-layer > .notice.warn .notice-body p")
            .is_empty()
    );
    s.assert_no_overflow();
    s.screenshot("long-legible-320");
    // The button at its end is reached.
    s.click("#over-long-close");
    s.wait_until("!document.querySelector('.over-layer')", 2000);
    s.assert_clean();
}

#[test]
fn its_place_is_set_on_the_root() {
    let mut s = Session::new();
    s.open(PAGE, View::desktop().lang("en"));
    show(&s);
    let at = "(() => { const r = document.querySelector('.over-layer > .notice').getBoundingClientRect(); \
              return [r.top, innerHeight - r.bottom, r.width, Math.abs(r.left + r.right - document.documentElement.clientWidth)]; })()";
    let set = |name: &str, value: &str| {
        s.eval_json(&format!(
            "document.documentElement.style.setProperty('{name}', '{value}')"
        ));
    };
    let now: Vec<f64> = s.eval(at);
    assert_eq!((now[0], now[2]), (8.0, 640.0), "{now:?}");
    assert!(now[3] < 1.0, "in the middle: {now:?}");
    set("--over-top", "100px");
    set("--over-width", "300px");
    let now: Vec<f64> = s.eval(at);
    assert_eq!((now[0], now[2]), (100.0, 300.0), "{now:?}");
    set("--over-top", "auto");
    set("--over-bottom", "40px");
    let now: Vec<f64> = s.eval(at);
    assert_eq!(now[1], 40.0, "at the bottom: {now:?}");
    // Higher than the window there: it stays inside, and scrolls.
    page_click(&s, "over-long");
    s.wait_for(".over-layer > .notice.warn", 2000);
    let layer: Vec<f64> = s.eval(
        "(() => { const l = document.querySelector('.over-layer'); const r = l.getBoundingClientRect(); \
         return [r.top, innerHeight - r.bottom, l.scrollHeight - l.clientHeight]; })()",
    );
    assert!(
        layer[0] >= 7.9 && layer[1] == 40.0 && layer[2] > 0.0,
        "{layer:?}"
    );
    s.assert_clean();
}

#[test]
fn in_forced_colours_it_has_an_edge_and_a_ground() {
    let mut s = Session::new();
    s.forced_colors(true);
    s.open(PAGE, View::small_phone().lang("en"));
    show(&s);
    page_click(&s, "over-lower");
    open_sheets(&s, 1);
    on_top(&s, "dialog[open]");
    let look: Vec<String> = s.eval(
        "(() => { const n = getComputedStyle(document.querySelector('.over-layer > .notice')); \
         const l = getComputedStyle(document.querySelector('.over-layer')); \
         return [n.borderTopStyle, n.borderTopWidth, n.backgroundColor, l.backgroundColor]; })()",
    );
    assert_eq!(look[0], "solid");
    assert_eq!(look[1], "3px");
    assert!(
        !look[2].ends_with(", 0)"),
        "the page shows through: {look:?}"
    );
    assert!(
        look[3].ends_with(", 0)"),
        "the layer has a ground: {look:?}"
    );
    s.screenshot("forced-colours-320");
    s.assert_clean();
}

// ---- a browser without popovers ---------------------------------------------------------------

#[test]
fn without_popovers_it_is_still_seen_and_pressed_over_a_sheet() {
    let mut s = Session::new();
    s.add_init_script(
        "delete HTMLElement.prototype.showPopover; delete HTMLElement.prototype.hidePopover;",
    );
    s.open(PAGE, EN);
    name_sheets(&s);
    show(&s);
    assert_eq!(s.attr(LAYER, "popover"), None);
    on_top(&s, "body");
    press_works(&s);
    page_click(&s, "over-lower");
    open_sheets(&s, 1);
    on_top(&s, "#sheet-lower");
    press_works(&s);
    s.press("Escape");
    open_sheets(&s, 0);
    on_top(&s, "body");
    s.assert_clean();
}

// ---- found by the review ----------------------------------------------------------------------

/// Turns the wheel down over the middle of what is in the window of the long notice.
fn wheel(s: &Session) {
    let (x, y): (f64, f64) = s.eval(
        "(() => { const r = document.querySelector('.over-layer > .notice.warn').getBoundingClientRect(); \
         return [r.left + r.width / 2, (Math.max(r.top, 0) + Math.min(r.bottom, innerHeight)) / 2]; })()",
    );
    let event = DispatchMouseEventParams::builder()
        .r#type(DispatchMouseEventType::MouseWheel)
        .x(x)
        .y(y)
        .delta_x(0.0)
        .delta_y(400.0)
        .build()
        .expect("a wheel event");
    s.block_on(s.page().execute(event)).expect("turn the wheel");
    s.sleep_ms(250);
}

/// The button at the end of the long notice can be pressed where it stands.
const LONG_END: &str = "(() => { const b = document.getElementById('over-long-close'); \
    const r = b.getBoundingClientRect(); \
    return b.contains(document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2)); })()";

#[test]
fn the_wheel_reaches_the_end_of_a_notice_higher_than_its_room() {
    let mut s = Session::new();
    for (bottom, two) in [(false, false), (false, true), (true, false), (true, true)] {
        s.open(PAGE, View::small_phone().lang("en"));
        if bottom {
            s.eval_json("document.documentElement.style.setProperty('--over-top', 'auto')");
            s.eval_json("document.documentElement.style.setProperty('--over-bottom', '40px')");
        }
        page_click(&s, "over-long");
        if two {
            page_click(&s, "over-first");
            s.wait_for(NOTICE, 2000);
        }
        s.wait_for(".over-layer > .notice.warn", 2000);
        let place = format!("at the bottom: {bottom}, two notices: {two}");
        assert!(!truth(&s, LONG_END), "{place}: the end is in view at once");
        for _ in 0..8 {
            if truth(&s, LONG_END) {
                break;
            }
            wheel(&s);
        }
        assert!(
            truth(&s, LONG_END),
            "{place}: the wheel does not reach the end"
        );
        // A notice alone scrolls inside itself, in both places.
        if !two {
            let inside: Vec<f64> = s.eval(
                "(() => { const n = document.querySelector('.over-layer > .notice.warn'); \
                 const l = document.querySelector('.over-layer'); \
                 return [n.scrollTop, l.scrollHeight - l.clientHeight]; })()",
            );
            assert!(inside[0] > 0.0 && inside[1] <= 0.0, "{place}: {inside:?}");
        }
        s.assert_clean();
    }
}

#[test]
fn a_servers_notices_stand_below_each_other_in_one_layer() {
    let mut s = Session::new();
    s.open_page("/maud/v0120-over-two", EN);
    assert_eq!(s.count(LAYER), 1);
    let below: bool = truth(
        &s,
        "(() => { const [a, b] = [...document.querySelectorAll('.over-layer > .notice')]; \
         const [r, q] = [a, b].map(n => n.getBoundingClientRect()); \
         const seen = (n, x) => n.contains(document.elementFromPoint(x.left + 9, x.top + 9)); \
         return r.top === 8 && q.top === r.bottom + 8 && seen(a, r) && seen(b, q); })()",
    );
    assert!(below, "one covers the other");
    s.assert_clean();
    s.assert_no_overflow();
}

#[test]
fn a_sheet_closed_by_the_browser_and_unset_at_once_gives_the_notice_back() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    name_sheets(&s);
    show(&s);
    page_click(&s, "over-lower");
    open_sheets(&s, 1);
    on_top(&s, "#sheet-lower");
    // The sheet's `open` is false before the dialog's `close` event comes.
    let _: bool = s.eval(
        "(() => { document.getElementById('sheet-lower').close(); \
         document.getElementById('over-shut').click(); return true; })()",
    );
    open_sheets(&s, 0);
    on_top(&s, "body");
    press_works(&s);
    s.assert_clean();
}

#[test]
fn something_the_app_adds_to_the_page_does_not_move_the_layer() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    show(&s);
    s.eval_json("document.body.appendChild(document.createElement('div')).id = 'portal'");
    s.focus("#over-press");
    page_click(&s, "over-second");
    s.wait_for(".over-layer > .notice.ok", 2000);
    s.sleep_ms(200);
    assert_eq!(s.focused().id, "over-press");
    assert!(truth(
        &s,
        "document.querySelector('.over-layer').nextElementSibling.id === 'portal'"
    ));
    s.assert_clean();
}

#[test]
fn a_focus_that_went_to_nothing_is_not_brought_back_later() {
    let mut s = Session::new();
    s.open(PAGE, View::desktop().lang("en"));
    s.focus("#over-words");
    show(&s);
    s.click("#over-press");
    // The focus goes to nothing (as a press on a blank part of the page does), then into the
    // notice again.
    s.eval_json("document.activeElement.blur()");
    s.wait_until("document.activeElement === document.body", 1000);
    s.click("#over-press");
    assert_eq!(s.focused().id, "over-press");
    s.click("#over-close");
    s.wait_until("!document.querySelector('.over-layer')", 2000);
    s.sleep_ms(150);
    assert!(
        truth(&s, "document.activeElement === document.body"),
        "the focus jumped to {}",
        s.focused().id
    );
    s.assert_clean();
}

#[test]
fn its_buttons_are_the_last_stops_of_the_page() {
    let mut s = Session::new();
    s.open(PAGE, EN);
    show(&s);
    let _: bool = s.eval(
        "(() => { const all = [...document.querySelectorAll('a[href], button, input, select, textarea, summary, [tabindex]')] \
         .filter(e => !e.disabled && e.tabIndex >= 0 && !e.closest('.over-layer, dialog:not([open])') \
           && e.getClientRects().length && getComputedStyle(e).visibility === 'visible'); \
         all[all.length - 1].focus(); return true; })()",
    );
    s.press("Tab");
    assert_eq!(s.focused().id, "over-press");
    s.press("Tab");
    assert_eq!(s.focused().id, "over-close");
    s.assert_clean();
}

#[test]
fn a_changed_text_alone_is_a_new_sentence() {
    let mut s = Session::new();
    s.add_init_script(EARS);
    s.open(PAGE, EN);
    show(&s);
    s.sleep_ms(1000);
    page_click(&s, "over-text");
    s.sleep_ms(1000);
    assert_eq!(
        said(&s),
        [
            "alert: Take cover. The gate is falling.",
            "alert: Take cover. The gate is falling, 1 m left."
        ]
    );
    assert_eq!(
        s.text(".over-layer .notice-body p:last-child"),
        "The gate is falling, 1 m left."
    );
    s.assert_clean();
}

//! 0.9.0: the maud twins of the browse widgets, in headless Chrome under the production CSP.
//! Chips with an icon and icon-only chips (`/maud/v090-chips`: 44 px squares, named by their hidden
//! text, a form that posts them), the end-of-list link with `/aba/aba-more.js` (`/maud/v090-more*`:
//! loads the next page into the list when its end nears the window or the link is pressed, once
//! per approach and never while busy, keeps the focus, falls back to the plain link, stops a
//! request when the page goes away) and the pager of a detail page with `/aba/aba-pager.js`
//! (`/maud/v090-pager-1` to `-5`: the arrow keys and a swipe follow its links, and leave a text
//! field, a modifier key and a slow or crooked swipe alone).

use aba_browser_tests::{Session, View, js_string};

const EN: View = View::phone().lang("en");
const DE: View = View::phone().lang("de");
const SMALL: View = View::small_phone().lang("en");

const CHIPS: &str = "/maud/v090-chips";
const MORE: &str = "/maud/v090-more";
const PAGER: &str = "/maud/v090-pager-3";

fn st(name: &str) -> String {
    format!("[data-state='{name}']")
}

fn at(name: &str, rest: &str) -> String {
    format!("{} {rest}", st(name))
}

/// The path (without the query) the page is on.
fn path(s: &Session) -> String {
    s.eval("location.pathname")
}

/// How many rows the list holds.
fn rows(s: &Session) -> usize {
    s.count("#recipes > li")
}

// ---- the pages are clean ----------------------------------------------------------------------

#[test]
fn the_maud_browse_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    for page in [
        CHIPS,
        MORE,
        "/maud/v090-more-3",
        "/maud/v090-more-short",
        PAGER,
        "/maud/v090-pager-1",
    ] {
        for view in View::all() {
            s.open_page(page, view);
            s.assert_clean();
            s.assert_no_overflow();
            assert!(s.exists("main#main h1"), "{page} has no h1");
            s.screenshot(&format!(
                "{}-{}",
                page.trim_start_matches("/maud/"),
                view.slug()
            ));
        }
    }
}

// ---- chips with an icon -----------------------------------------------------------------------

#[test]
fn chips_with_an_icon_show_icon_then_text_and_the_text_names_the_chip() {
    let mut s = Session::new();
    s.open_page(CHIPS, EN);
    let chip = at("chips-icons", "label.chip:has(input[value=veg])");
    assert_eq!(s.count(&format!("{chip} > .icon + span")), 1);
    assert_eq!(s.text(&format!("{chip} > span")), "Vegetarian");
    let veg = s.ax_of(&at("chips-icons", "input[value=veg]"));
    assert_eq!(
        (veg.role.as_str(), veg.name.as_str()),
        ("checkbox", "Vegetarian")
    );
    // The icon is drawn inside the chip's own height, before the text.
    let (icon, text): (f64, f64) = s.eval(&format!(
        "(() => [document.querySelector({}).getBoundingClientRect().right, \
         document.querySelector({}).getBoundingClientRect().left])()",
        js_string(&format!("{chip} > .icon")),
        js_string(&format!("{chip} > span"))
    ));
    assert!(icon <= text + 0.5, "icon right {icon}, text left {text}");
    s.assert_clean();
}

#[test]
fn icon_only_chips_are_44_px_squares_that_fit_a_small_phone_in_rows() {
    let mut s = Session::new();
    for view in [EN, SMALL] {
        s.open_page(CHIPS, view);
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
}

#[test]
fn icon_only_chips_are_named_by_their_hidden_text_and_have_a_tooltip() {
    let mut s = Session::new();
    s.open_page(CHIPS, EN);
    let state = "chips-icons-only";
    let quick = s.ax_of(&at(state, "input[value=quick]"));
    assert_eq!(
        (quick.role.as_str(), quick.name.as_str()),
        ("checkbox", "Quick")
    );
    // The app's title where it gave one, else the chip's text.
    assert_eq!(
        s.attr(&at(state, "input[value=quick]"), "title").as_deref(),
        Some("Under 30 minutes")
    );
    assert_eq!(
        s.attr(&at(state, "input[value=veg]"), "title").as_deref(),
        Some("Vegetarian")
    );
    // The text is hidden to the eye.
    assert!(s.eval::<bool>(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); \
         return r.width <= 1 && r.height <= 1; }})()",
        js_string(&at(state, "label.chip.icon-only .sr-only"))
    )));
    s.screenshot("maud-chips-icons-only-390-en");
    s.assert_clean();
}

#[test]
fn icon_only_chips_toggle_by_click_and_space_and_a_form_posts_them() {
    let mut s = Session::new();
    s.open_page(CHIPS, EN);
    let state = "chips-icons-only";
    // A click on the chip toggles its input (the input covers the pill).
    s.click(&at(state, "input[value=veg]"));
    assert!(s.eval::<bool>(&format!(
        "document.querySelector({}).checked",
        js_string(&at(state, "input[value=veg]"))
    )));
    s.focus(&at(state, "input[value=fav]"));
    s.press(" ");
    s.click(&at(state, "button[type=submit]"));
    s.wait_posted(&["diet=veg", "diet=fav"]);
    // An off chip sends nothing; the answer page shows the same states in the same language.
    assert_eq!(s.attr("html", "lang").as_deref(), Some("en"));
    s.assert_clean();
}

#[test]
fn an_icon_only_chip_that_is_on_looks_different_from_one_that_is_off() {
    let mut s = Session::new();
    s.open_page(CHIPS, EN);
    let state = "chips-icons-only";
    s.click(&at(state, "input[value=veg]"));
    let bg = |value: &str| -> String {
        s.eval(&format!(
            "getComputedStyle(document.querySelector({})).backgroundColor",
            js_string(&at(state, &format!("label.chip:has(input[value={value}])")))
        ))
    };
    assert_ne!(bg("veg"), bg("quick"), "on and off look the same");
    // No check mark is squeezed into the square.
    let mark: String = s.eval(&format!(
        "getComputedStyle(document.querySelector({}), '::before').display",
        js_string(&at(state, "label.chip:has(input[value=veg])"))
    ));
    assert_eq!(mark, "none");
}

#[test]
fn icon_only_radio_chips_move_with_the_arrow_keys() {
    let mut s = Session::new();
    s.open_page(CHIPS, EN);
    let state = "chips-icons-radio";
    s.focus(&at(state, "input[value=new]"));
    s.press("ArrowRight");
    assert!(s.eval::<bool>(&format!(
        "document.querySelector({}).checked",
        js_string(&at(state, "input[value=fav]"))
    )));
    s.assert_clean();
}

// ---- the end-of-list link ---------------------------------------------------------------------

/// Scrolls so that the end element is `gap` px below the window's bottom edge (negative: inside).
fn scroll_end_to(s: &Session, gap: i32) {
    s.eval_json(&format!(
        "(() => {{ const e = document.querySelector('.scroll-more'); \
         window.scrollTo(0, window.scrollY + e.getBoundingClientRect().top - window.innerHeight - ({gap})); }})()"
    ));
}

/// How often the page asked for `slug` (a fetch is a resource entry).
fn asked(s: &Session, slug: &str) -> u32 {
    s.eval(&format!(
        "performance.getEntriesByType('resource').filter(e => e.name.includes({})).length",
        js_string(slug)
    ))
}

#[test]
fn the_end_of_the_list_is_a_link_with_a_name_a_target_and_a_loading_text() {
    let mut s = Session::new();
    s.open_page(MORE, EN);
    assert_eq!(rows(&s), 20);
    let link = s.ax_of(".scroll-more-btn");
    assert_eq!(
        (link.role.as_str(), link.name.as_str()),
        ("link", "Load more")
    );
    assert_eq!(
        s.attr(".scroll-more-btn", "href").as_deref(),
        Some("/maud/v090-more-2?lang=en")
    );
    assert_eq!(
        s.attr(".scroll-more", "data-loading").as_deref(),
        Some("Loading \u{2026}")
    );
    s.open_page(MORE, DE);
    assert_eq!(s.text(".scroll-more-btn"), "Mehr laden");
    assert_eq!(
        s.attr(".scroll-more", "data-loading").as_deref(),
        Some("L\u{e4}dt \u{2026}")
    );
    s.assert_clean();
}

#[test]
fn it_looks_like_the_leptos_button() {
    let mut s = Session::new();
    s.open("/widgets/scroll-more", EN);
    s.wait_for(".scroll-more-btn", 3000);
    let measure = |s: &Session| -> Vec<String> {
        s.eval(
            "(() => { const e = document.querySelector('.scroll-more-btn'); const c = getComputedStyle(e); \
             const r = e.getBoundingClientRect(); \
             return [r.height.toFixed(1), c.fontSize, c.fontWeight, c.color, c.backgroundColor, c.borderRadius]; })()",
        )
    };
    let leptos = measure(&s);
    s.open_page(MORE, EN);
    let maud = measure(&s);
    assert_eq!(leptos, maud, "the same height, type, colours and corners");
}

#[test]
fn nearing_the_window_loads_the_next_page_once_per_approach() {
    let mut s = Session::new();
    s.open_page(MORE, EN);
    s.sleep_ms(300);
    assert_eq!(asked(&s, "v090-more-2"), 0, "out of range at first");
    scroll_end_to(&s, 1200);
    s.sleep_ms(300);
    assert_eq!(asked(&s, "v090-more-2"), 0, "outside the margin");
    scroll_end_to(&s, 50);
    s.wait_until(
        "document.querySelectorAll('#recipes > li').length === 40",
        5000,
    );
    s.wait_until(
        "!document.querySelector('.scroll-more-btn').hasAttribute('aria-busy')",
        3000,
    );
    s.sleep_ms(300);
    assert_eq!(asked(&s, "v090-more-2"), 1, "once");
    // The link now leads on to the page after, the list went on, the page did not reload.
    assert_eq!(
        s.attr(".scroll-more-btn", "href").as_deref(),
        Some("/maud/v090-more-3?lang=en")
    );
    assert_eq!(s.text(".scroll-more-btn"), "Load more");
    assert!(!s.exists(".scroll-more-btn .spinner"));
    assert_eq!(
        s.text("#recipes > li:nth-child(21) .row-title"),
        "Recipe 21"
    );
    assert_eq!(asked(&s, "v090-more-3"), 0, "the end is out of range again");
    // The next approach asks for the page after.
    scroll_end_to(&s, 50);
    s.wait_until(
        "document.querySelectorAll('#recipes > li').length === 47",
        5000,
    );
    s.assert_clean();
}

#[test]
fn the_last_page_takes_the_element_away_and_the_focus_goes_to_the_new_rows() {
    let mut s = Session::new();
    s.open_page("/maud/v090-more-2", EN);
    s.focus(".scroll-more-btn");
    s.press("Enter");
    s.wait_until(
        "document.querySelectorAll('#recipes > li').length === 27",
        5000,
    );
    s.wait_until("!document.querySelector('.scroll-more')", 3000);
    // Nothing is left to ask for, and the focus did not fall to the page: it is on the first new row.
    let focused = s.focused();
    assert_eq!(focused.tag, "a", "{focused:?}");
    assert_eq!(focused.text, "Recipe 41");
    assert!(s.exists("#after"));
    s.assert_clean();
}

#[test]
fn pressing_the_link_by_keyboard_loads_and_keeps_the_focus_on_it() {
    let mut s = Session::new();
    s.open_page(MORE, EN);
    s.focus(".scroll-more-btn");
    s.press("Enter");
    s.wait_until(
        "document.querySelectorAll('#recipes > li').length === 40",
        5000,
    );
    s.wait_until(
        "!document.querySelector('.scroll-more-btn').hasAttribute('aria-busy')",
        3000,
    );
    assert_eq!(path(&s), "/maud/v090-more", "the page did not change");
    assert_eq!(s.focused().class, "btn ghost scroll-more-btn");
    s.assert_clean();
}

#[test]
fn a_short_first_page_asks_for_the_next_one_at_once() {
    let mut s = Session::new();
    s.open_page("/maud/v090-more-short", EN);
    // 3 rows, then the 20 of the next page; that is long enough to leave the window.
    s.wait_until(
        "document.querySelectorAll('#recipes > li').length === 23",
        5000,
    );
    s.sleep_ms(400);
    assert_eq!(rows(&s), 23, "and no further");
    assert_eq!(
        s.attr(".scroll-more-btn", "href").as_deref(),
        Some("/maud/v090-more-3?lang=en")
    );
    s.assert_clean();
}

#[test]
fn a_page_without_the_list_and_a_page_that_is_gone_are_followed_as_links() {
    let mut s = Session::new();
    s.open_page("/maud/v090-more-nolist", EN);
    s.click(".scroll-more-btn");
    s.wait_loaded("location.pathname === '/maud/v090-pager-1'", 5000);
    s.open_page("/maud/v090-more-broken", EN);
    s.click(".scroll-more-btn");
    s.wait_loaded("location.pathname === '/maud/v090-more-gone'", 5000);
}

#[test]
fn without_the_script_it_is_a_link_to_the_next_page() {
    let mut s = Session::new();
    // A browser without fetch: the script does nothing.
    s.add_init_script("window.fetch = undefined;");
    s.open_page(MORE, EN);
    s.click(".scroll-more-btn");
    s.wait_loaded("location.pathname === '/maud/v090-more-2'", 5000);
    assert_eq!(rows(&s), 20, "the next page, in full");
    assert!(s.exists(".scroll-more-btn"));
}

#[test]
fn a_modifier_click_is_left_to_the_browser() {
    let mut s = Session::new();
    s.open_page(MORE, EN);
    // A page-level listener sees what the script did to the click and then stops it, so that the
    // test page stays.
    let seen: Vec<bool> = s.eval(
        "(() => { const out = []; \
         document.addEventListener('click', e => { out.push(e.defaultPrevented); e.preventDefault(); }, { once: false }); \
         const link = document.querySelector('.scroll-more-btn'); \
         link.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, ctrlKey: true, button: 0 })); \
         link.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, metaKey: true, button: 0 })); \
         return out; })()",
    );
    assert_eq!(seen, [false, false], "the script left both alone");
    s.sleep_ms(200);
    assert_eq!(rows(&s), 20);
}

/// A fetch that never answers and an abort that rejects it, as a slow server would show.
const SLOW_FETCH: &str = "window.__fetches = []; \
    window.fetch = (url, options) => { window.__fetches.push({ url, signal: options.signal }); \
    return new Promise((_, reject) => options.signal.addEventListener('abort', \
    () => reject(new DOMException('aborted', 'AbortError')))); };";

#[test]
fn while_a_page_loads_the_link_is_busy_asks_nothing_more_and_stops_when_the_page_goes_away() {
    let mut s = Session::new();
    s.add_init_script(SLOW_FETCH);
    s.open_page(MORE, EN);
    s.click(".scroll-more-btn");
    s.wait_until(
        "document.querySelector('.scroll-more-btn').getAttribute('aria-busy') === 'true'",
        3000,
    );
    // The spinner and the loading text show; busy says so to a screen reader without disabling.
    assert_eq!(s.text(".scroll-more-btn"), "Loading \u{2026}");
    assert!(s.exists(".scroll-more-btn .spinner.small"));
    assert_eq!(
        s.attr(".scroll-more-btn", "aria-disabled").as_deref(),
        Some("true")
    );
    assert!(s.attr(".scroll-more-btn", "disabled").is_none());
    // A second press and the observer ask nothing while it runs.
    s.click(".scroll-more-btn");
    scroll_end_to(&s, -50);
    s.sleep_ms(300);
    assert_eq!(
        s.eval::<u32>("window.__fetches.length"),
        1,
        "never while busy"
    );
    assert_eq!(
        s.eval::<String>("window.__fetches[0].url"),
        "/maud/v090-more-2?lang=en"
    );
    // The page goes away: the request is stopped, and a page restored from the cache is as before.
    s.eval_json("window.dispatchEvent(new Event('pagehide'))");
    s.wait_until("window.__fetches[0].signal.aborted", 2000);
    s.wait_until(
        "!document.querySelector('.scroll-more-btn').hasAttribute('aria-busy')",
        2000,
    );
    assert_eq!(s.text(".scroll-more-btn"), "Load more");
    assert!(!s.exists(".scroll-more-btn .spinner"));
}

// ---- the pager --------------------------------------------------------------------------------

#[test]
fn the_pager_is_two_links_and_the_position_in_the_pages_language() {
    let mut s = Session::new();
    s.open_page(PAGER, EN);
    assert_eq!(s.text(".sheet-position"), "3 of 5");
    let next = s.ax_of(".sheet-pager a[rel=next]");
    assert_eq!((next.role.as_str(), next.name.as_str()), ("link", "Next"));
    assert_eq!(
        s.attr(".sheet-pager a[rel=next]", "href").as_deref(),
        Some("/maud/v090-pager-4?lang=en")
    );
    assert_eq!(
        s.attr(".sheet-pager a[rel=prev]", "title").as_deref(),
        Some("Previous")
    );
    s.open_page(PAGER, DE);
    assert_eq!(s.text(".sheet-position"), "3 von 5");
    s.assert_clean();
}

#[test]
fn an_arrow_at_an_end_is_no_link_and_takes_no_focus() {
    let mut s = Session::new();
    s.open_page("/maud/v090-pager-1", EN);
    let first = ".sheet-pager a[aria-disabled=true]";
    assert_eq!(s.count(first), 1);
    assert!(s.attr(first, "href").is_none());
    // A link without an address takes no focus: asking for it leaves the focus where it was.
    assert!(!s.eval::<bool>(&format!(
        "(() => {{ const e = document.querySelector({}); e.focus(); return document.activeElement === e; }})()",
        js_string(first)
    )));
    // Dimmed, and told so.
    assert_eq!(s.ax_of(first).prop("disabled"), "true");
    let opacity: String = s.eval(&format!(
        "getComputedStyle(document.querySelector({})).opacity",
        js_string(first)
    ));
    assert_eq!(opacity, "0.45");
    // Backwards from the field after the pager: the one link, then past the dimmed arrow.
    s.focus("#note");
    s.press("Shift+Tab");
    assert_eq!(
        s.attr(".sheet-pager a:focus", "rel").as_deref(),
        Some("next")
    );
    s.press("Shift+Tab");
    assert!(
        !s.exists(".sheet-pager a:focus"),
        "the dimmed arrow took the focus"
    );
    s.screenshot("maud-pager-first-390-en");
}

#[test]
fn the_arrow_keys_follow_the_links_and_stop_at_the_ends() {
    let mut s = Session::new();
    s.open_page(PAGER, EN);
    s.press("ArrowRight");
    s.wait_loaded("location.pathname === '/maud/v090-pager-4'", 5000);
    s.press("ArrowLeft");
    s.wait_loaded("location.pathname === '/maud/v090-pager-3'", 5000);
    s.press("ArrowLeft");
    s.wait_loaded("location.pathname === '/maud/v090-pager-2'", 5000);
    s.press("ArrowLeft");
    s.wait_loaded("location.pathname === '/maud/v090-pager-1'", 5000);
    // Nothing before the first item.
    s.press("ArrowLeft");
    s.sleep_ms(400);
    assert_eq!(path(&s), "/maud/v090-pager-1");
    s.assert_clean();
}

#[test]
fn the_keys_leave_a_text_field_a_modifier_and_a_right_to_left_page_alone_or_turned_round() {
    let mut s = Session::new();
    s.open_page(PAGER, EN);
    // A text field uses the arrows for its caret.
    s.focus("#note");
    s.type_text("abc");
    s.press("ArrowLeft");
    s.press("ArrowRight");
    s.sleep_ms(300);
    assert_eq!(path(&s), PAGER);
    // A modifier belongs to the browser (Alt+Left is "back").
    s.eval_json("document.activeElement.blur()");
    s.press("Shift+ArrowRight");
    s.press("Control+ArrowRight");
    s.sleep_ms(300);
    assert_eq!(path(&s), PAGER);
    // Right to left: the arrow on the left goes forward.
    s.eval_json("document.documentElement.dir = 'rtl'");
    s.press("ArrowLeft");
    s.wait_loaded("location.pathname === '/maud/v090-pager-4'", 5000);
}

#[test]
fn a_pressed_arrow_link_goes_there_with_or_without_the_script() {
    let mut s = Session::new();
    s.open_page(PAGER, EN);
    s.click(".sheet-pager a[rel=next]");
    s.wait_loaded("location.pathname === '/maud/v090-pager-4'", 5000);
    s.focus(".sheet-pager a[rel=prev]");
    s.press("Enter");
    s.wait_loaded("location.pathname === '/maud/v090-pager-3'", 5000);
}

#[test]
fn a_quick_swipe_sideways_follows_the_links() {
    let mut s = Session::new();
    s.open_page(PAGER, EN);
    // The finger moves to the left: the next item.
    s.swipe("main", -90.0, 6.0, 200);
    s.wait_loaded("location.pathname === '/maud/v090-pager-4'", 5000);
    // To the right: the previous one.
    s.swipe("main", 90.0, -6.0, 200);
    s.wait_loaded("location.pathname === '/maud/v090-pager-3'", 5000);
    s.assert_clean();
}

#[test]
fn a_short_slow_crooked_mouse_or_text_field_swipe_does_nothing() {
    let mut s = Session::new();
    s.open_page(PAGER, EN);
    s.swipe("main", -40.0, 0.0, 200);
    s.swipe("main", -90.0, 80.0, 200);
    s.swipe("main", -90.0, 0.0, 700);
    s.swipe_as("main", -90.0, 0.0, 200, "mouse");
    s.swipe("#note", -90.0, 0.0, 200);
    s.sleep_ms(400);
    assert_eq!(path(&s), PAGER, "no swipe counted");
    // The same swipe from the page does.
    s.swipe("main", -90.0, 0.0, 200);
    s.wait_loaded("location.pathname === '/maud/v090-pager-4'", 5000);
}

#[test]
fn the_page_leaves_sideways_moves_to_the_script_and_keeps_scrolling() {
    let mut s = Session::new();
    s.open_page(PAGER, EN);
    let action: String = s.eval("getComputedStyle(document.querySelector('main')).touchAction");
    assert_eq!(action, "pan-y pinch-zoom");
    s.screenshot("maud-pager-390-en");
}

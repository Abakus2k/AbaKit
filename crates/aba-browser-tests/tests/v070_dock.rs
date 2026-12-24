//! The browser tests of the 0.7.0 floating button and dock: the gallery page
//! (`/widgets/floating-dock`, in the real app frame) and its maud twin (`/maud/floating-dock`) in
//! headless Chrome under the production CSP. Clean and without overflow in every view; the live
//! markup against the contract's fixtures (tests/contract/dock/); then the placement the theme
//! owns: above the tab bar on a phone, at the bottom edge beside the side navigation from 900 px
//! (the start corner beside the bar, in the compact density too), the layer between the page and
//! the toasts, a dock above the button, a discard bar that lifts them, the room the page keeps for
//! the button. Each test fails without the rule it covers.

use aba_browser_tests::{Session, View, js_string};

const PAGE: &str = "/widgets/floating-dock";
const MAUD: &str = "/maud/floating-dock";

/// A phone, a small phone and a desktop in English: the texts of the fixtures.
const PHONE: View = View::phone().lang("en");
const SMALL: View = View::small_phone().lang("en");
const DESKTOP: View = View::desktop().lang("en");

/// [left, top, right, bottom] of the first element at `selector`.
fn rect(s: &Session, selector: &str) -> [f64; 4] {
    let r: Vec<f64> = s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); \
         return [r.left, r.top, r.right, r.bottom]; }})()",
        js_string(selector)
    ));
    [r[0], r[1], r[2], r[3]]
}

/// The window the fixed pieces stand in: the document's client width (without a scroll bar) and
/// height.
fn window(s: &Session) -> (f64, f64) {
    let v: Vec<f64> =
        s.eval("[document.documentElement.clientWidth, document.documentElement.clientHeight]");
    (v[0], v[1])
}

/// A computed style property of the first element at `selector`.
fn style(s: &Session, selector: &str, property: &str) -> String {
    s.eval(&format!(
        "getComputedStyle(document.querySelector({})).getPropertyValue({})",
        js_string(selector),
        js_string(property),
    ))
}

/// Flips the switch `id` of the page (a click through the script: a dock may cover the row).
fn flip(s: &Session, id: &str) {
    let _: bool = s.eval(&format!(
        "(document.getElementById({}).click(), true)",
        js_string(id)
    ));
}

/// Scrolls the page to its end.
fn scroll_to_end(s: &Session) {
    let _: bool = s.eval("(window.scrollTo(0, document.documentElement.scrollHeight), true)");
    s.wait_until(
        "Math.ceil(window.scrollY + window.innerHeight) >= document.documentElement.scrollHeight - 1",
        3000,
    );
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1.0
}

#[test]
fn both_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page(PAGE);
    for view in View::all() {
        s.open_page(MAUD, view);
        s.assert_clean();
        s.assert_no_overflow();
        assert!(s.exists("main#main h1"), "no h1");
        s.screenshot(&format!("maud-floating-dock-{}", view.slug()));
    }
}

#[test]
fn the_live_markup_is_the_contracts() {
    let mut s = Session::new();
    s.open(PAGE, PHONE);
    let same = |s: &Session, selector: &str, name: &str| {
        aba_contract::assert_fixture(name, &s.outer_html(selector));
    };
    same(&s, ".fab", "dock/fab");
    same(&s, ".dock", "dock/dock");
    flip(&s, "t-extended");
    s.wait_for(".fab.extended", 3000);
    same(&s, ".fab", "dock/fab-extended");
    flip(&s, "t-extended");
    flip(&s, "t-button-start");
    s.wait_for(".fab.start", 3000);
    // The fixture of the link has an address; the button of the page has none, so it is the
    // start corner's class that is compared here.
    assert_eq!(s.attr(".fab", "class").as_deref(), Some("fab start"));
    flip(&s, "t-dock-start");
    s.wait_for(".dock.start", 3000);
    same(&s, ".dock.start", "dock/dock-start");
    s.assert_clean();
}

#[test]
fn the_names_are_the_apps_and_the_built_in_one_in_both_languages() {
    let mut s = Session::new();
    s.open(PAGE, PHONE);
    s.assert_ax("button", "New recipe");
    s.assert_ax("region", "Given values");
    flip(&s, "t-dock-start");
    s.wait_for(".dock.start", 3000);
    s.assert_ax("region", "Pinned panel");
    s.open(PAGE, View::phone().lang("de"));
    s.assert_ax("button", "Neues Rezept");
    s.assert_ax("region", "Gegebene Werte");
    flip(&s, "t-dock-start");
    s.wait_for(".dock.start", 3000);
    s.assert_ax("region", "Angeheftetes Panel");
    // Extended: the text names it, the tooltip goes (it would say the same twice).
    flip(&s, "t-extended");
    s.wait_for(".fab.extended", 3000);
    assert_eq!(s.attr(".fab", "aria-label"), None);
    assert_eq!(s.text(".fab span"), "Neues Rezept");
    s.assert_clean();
}

#[test]
fn a_phone_has_the_button_above_the_tab_bar_and_it_stays_while_the_page_scrolls() {
    let mut s = Session::new();
    for view in [PHONE, SMALL] {
        s.open(PAGE, view);
        let (width, height) = window(&s);
        let nav = rect(&s, ".nav");
        let at = rect(&s, ".fab");
        assert_eq!(style(&s, ".fab", "position"), "fixed");
        assert!(close(at[2], width - 12.0), "{view:?}: right edge {at:?}");
        assert!(
            close(at[3], height - 64.0 - 12.0),
            "{view:?}: above the bar {at:?}"
        );
        assert!(
            at[3] <= nav[1],
            "the button is above the tab bar: {at:?} {nav:?}"
        );
        assert!(
            close(at[2] - at[0], 56.0) && close(at[3] - at[1], 56.0),
            "{at:?}"
        );
        // The layer: over the tab bar's (20) and under the toasts' (40).
        assert_eq!(style(&s, ".fab", "z-index"), "30");
        assert_eq!(style(&s, ".toasts", "z-index"), "40");
        assert_eq!(style(&s, ".nav", "z-index"), "20");
        // The page scrolls, the button does not move.
        let _: bool = s.eval("(window.scrollTo(0, 600), true)");
        s.wait_until("window.scrollY > 300", 3000);
        assert_eq!(rect(&s, ".fab"), at, "{view:?}");
    }
    // The start corner: the other side of the window.
    flip(&s, "t-button-start");
    s.wait_for(".fab.start", 3000);
    let at = rect(&s, ".fab");
    assert!(close(at[0], 12.0), "{at:?}");
    s.assert_clean();
}

#[test]
fn from_900_px_the_button_stands_at_the_bottom_edge_and_the_start_corner_beside_the_side_bar() {
    let mut s = Session::new();
    s.open(PAGE, DESKTOP);
    let (width, height) = window(&s);
    let at = rect(&s, ".fab");
    assert!(
        close(at[2], width - 24.0) && close(at[3], height - 24.0),
        "{at:?}"
    );
    // The start corner: 24 px right of the side bar (232 px wide).
    flip(&s, "t-button-start");
    s.wait_for(".fab.start", 3000);
    let nav = rect(&s, ".nav");
    assert!(close(nav[2], 232.0), "{nav:?}");
    let at = rect(&s, ".fab");
    assert!(close(at[0], nav[2] + 24.0), "{at:?} {nav:?}");
    assert!(close(at[3], height - 24.0), "{at:?}");
    // The compact density has a narrower bar, and the corner follows it.
    s.open(&format!("{PAGE}?density=compact"), DESKTOP);
    flip(&s, "t-button-start");
    s.wait_for(".fab.start", 3000);
    let nav = rect(&s, ".nav");
    assert!(close(nav[2], 184.0), "{nav:?}");
    assert!(close(rect(&s, ".fab")[0], nav[2] + 24.0));
    s.assert_clean();
}

/// Waits for a toast that stands still: it slides in from 8 px below, as far as the room between
/// it and the button.
fn toast_stands(s: &Session) {
    s.wait_for(".toasts .toast", 3000);
    s.wait_until(
        "document.querySelector('.toasts .toast').getAnimations().length === 0",
        3000,
    );
}

#[test]
fn toasts_stand_above_the_button_and_never_cover_it() {
    let mut s = Session::new();
    for view in [PHONE, DESKTOP] {
        s.open(PAGE, view);
        s.click("#t-toast");
        toast_stands(&s);
        let toast = rect(&s, ".toasts .toast");
        let fab = rect(&s, ".fab");
        assert!(
            toast[3] <= fab[1],
            "{view:?}: the toast {toast:?} ends above the button {fab:?}"
        );
        // And the button still takes the tap: it is the topmost element at its middle.
        assert!(s.eval::<bool>(
            "(() => { const r = document.querySelector('.fab').getBoundingClientRect(); \
             const e = document.elementFromPoint((r.left + r.right) / 2, (r.top + r.bottom) / 2); \
             return !!e && !!e.closest('.fab'); })()"
        ));
    }
    // While a discard bar raises the button, the toasts rise with it and still stand above it.
    for view in [PHONE, DESKTOP] {
        s.open(PAGE, view);
        flip(&s, "t-discard");
        s.wait_for(".discard-bar", 3000);
        s.wait_until(
            "getComputedStyle(document.documentElement).getPropertyValue('--discard-h').trim() !== ''",
            3000,
        );
        s.click("#t-toast");
        toast_stands(&s);
        let toast = rect(&s, ".toasts .toast");
        let fab = rect(&s, ".fab");
        assert!(
            toast[3] <= fab[1],
            "{view:?}: with a discard bar the toast {toast:?} ends above the button {fab:?}"
        );
    }
    // Without the button the toasts keep their place (the lift is for the button only).
    s.open(PAGE, PHONE);
    flip(&s, "t-button");
    s.wait_until("!document.querySelector('.fab')", 3000);
    s.click("#t-toast");
    s.wait_for(".toasts .toast", 3000);
    let (_, height) = window(&s);
    assert!(close(rect(&s, ".toasts")[3], height - 64.0 - 12.0));
    s.assert_clean();
}

#[test]
fn a_dock_stands_above_the_button_of_its_corner_and_scrolls_inside() {
    let mut s = Session::new();
    s.open(PAGE, PHONE);
    let (width, height) = window(&s);
    let fab = rect(&s, ".fab");
    let dock = rect(&s, ".dock");
    assert_eq!(style(&s, ".dock", "position"), "fixed");
    assert_eq!(style(&s, ".dock", "z-index"), "30");
    assert!(
        dock[3] <= fab[1],
        "a phone: the dock is above the button {dock:?} {fab:?}"
    );
    assert!(close(dock[2], width - 12.0), "{dock:?}");
    // The start dock on a phone is above the button's row too (it would cover the button).
    flip(&s, "t-dock-end");
    flip(&s, "t-dock-start");
    s.wait_for(".dock.start", 3000);
    let dock = rect(&s, ".dock.start");
    assert!(dock[3] <= fab[1], "{dock:?} {fab:?}");
    assert!(close(dock[0], 12.0), "{dock:?}");
    // A tall dock keeps to its share of the window and scrolls inside.
    flip(&s, "t-dock-start");
    flip(&s, "t-dock-end");
    flip(&s, "t-dock-tall");
    s.wait_for(".dock p:nth-child(5)", 3000);
    let tall = rect(&s, ".dock");
    assert!(tall[3] - tall[1] <= height * 0.42 + 1.0, "{tall:?}");
    assert!(s.eval::<bool>(
        "(() => { const d = document.querySelector('.dock'); return d.scrollHeight > d.clientHeight; })()"
    ));
    assert_eq!(style(&s, ".dock", "overflow-y"), "auto");
    s.open(PAGE, DESKTOP);
    let (width, height) = window(&s);
    let fab = rect(&s, ".fab");
    let dock = rect(&s, ".dock");
    // From 900 px a dock is above the button in the button's corner...
    assert!(
        dock[3] <= fab[1] && close(dock[2], width - 24.0),
        "{dock:?} {fab:?}"
    );
    // ... and at the bottom edge, beside the side bar, in the other corner.
    flip(&s, "t-dock-start");
    s.wait_for(".dock.start", 3000);
    let nav = rect(&s, ".nav");
    let start = rect(&s, ".dock.start");
    assert!(close(start[3], height - 24.0), "{start:?}");
    assert!(close(start[0], nav[2] + 24.0), "{start:?} {nav:?}");
    // A dock without a button stands at the bottom edge.
    flip(&s, "t-button");
    s.wait_until("!document.querySelector('.fab')", 3000);
    assert!(close(rect(&s, ".dock:not(.start)")[3], height - 24.0));
    s.assert_clean();
}

#[test]
fn a_discard_bar_lifts_the_pieces_above_it() {
    let mut s = Session::new();
    for view in [PHONE, DESKTOP] {
        s.open(PAGE, view);
        flip(&s, "t-discard");
        s.wait_for(".discard-bar", 3000);
        // The bar writes its height; the theme reads it.
        s.wait_until(
            "getComputedStyle(document.documentElement).getPropertyValue('--discard-h').trim() !== ''",
            3000,
        );
        let bar = rect(&s, ".discard-bar");
        let fab = rect(&s, ".fab");
        let (_, height) = window(&s);
        assert!(bar[3] <= height, "the bar sticks in the window {bar:?}");
        assert!(
            fab[3] <= bar[1],
            "{view:?}: the button {fab:?} is above the bar {bar:?}"
        );
        // The button is still where a thumb finds it: not far above the bar.
        assert!(bar[1] - fab[3] < 24.0, "{fab:?} {bar:?}");
    }
    s.assert_clean();
}

#[test]
fn the_page_keeps_room_for_the_button_at_its_end_and_in_the_scroll_padding() {
    let mut s = Session::new();
    for view in [PHONE, DESKTOP] {
        s.open(PAGE, view);
        scroll_to_end(&s);
        let fab = rect(&s, ".fab");
        let end = rect(&s, "#page-end");
        assert!(
            end[3] <= fab[1],
            "{view:?}: the last line {end:?} ends above the button {fab:?}"
        );
        // A control that gets the focus is scrolled to above the button (WCAG 2.4.11).
        let (_, height) = window(&s);
        let padding: f64 =
            s.eval("parseFloat(getComputedStyle(document.documentElement).scrollPaddingBottom)");
        assert!(
            padding >= height - fab[1],
            "{view:?}: the scroll padding {padding} keeps {} free",
            height - fab[1]
        );
        // Without the button the page's padding is the old one.
        let before: f64 =
            s.eval("parseFloat(getComputedStyle(document.querySelector('.main')).paddingBottom)");
        flip(&s, "t-button");
        s.wait_until("!document.querySelector('.fab')", 3000);
        let after: f64 =
            s.eval("parseFloat(getComputedStyle(document.querySelector('.main')).paddingBottom)");
        assert!(before > after, "{view:?}: {before} against {after}");
    }
    s.assert_clean();
}

#[test]
fn the_button_is_reached_by_the_keyboard_and_does_what_it_says() {
    let mut s = Session::new();
    s.open(PAGE, PHONE);
    s.focus(".fab");
    assert_eq!(s.focused().tag, "button");
    assert_eq!(s.focused().label, "New recipe");
    s.press("Enter");
    s.wait_for(".toasts .toast", 3000);
    assert!(s.text(".toasts .toast").contains("Pressed"));
    // The focus ring is drawn on the button.
    s.focus(".fab");
    assert_ne!(style(&s, ".fab:focus-visible", "outline-style"), "none");
    s.assert_clean();
}

#[test]
fn the_maud_twin_stands_where_the_leptos_widget_does() {
    let mut s = Session::new();
    s.open_page(MAUD, PHONE);
    let (width, height) = window(&s);
    let end = rect(&s, ".fab:not(.start)");
    assert!(
        close(end[2], width - 12.0) && close(end[3], height - 64.0 - 12.0),
        "{end:?}"
    );
    let start = rect(&s, ".fab.start");
    assert!(
        close(start[0], 12.0) && close(start[3], end[3]),
        "{start:?}"
    );
    assert!(rect(&s, ".dock")[3] <= end[1]);
    s.assert_ax("link", "New recipe");
    s.assert_ax("link", "Add a line");
    s.assert_ax("region", "Given values");
    assert_eq!(style(&s, ".fab", "z-index"), "30");
    s.open_page(MAUD, DESKTOP);
    let (width, height) = window(&s);
    let end = rect(&s, ".fab:not(.start)");
    assert!(
        close(end[2], width - 24.0) && close(end[3], height - 24.0),
        "{end:?}"
    );
    let nav = rect(&s, ".nav");
    let start = rect(&s, ".fab.start");
    assert!(close(start[0], nav[2] + 24.0), "{start:?} {nav:?}");
    // The page's last line is clear of the buttons, as on the Leptos page.
    scroll_to_end(&s);
    assert!(rect(&s, "#page-end")[3] <= rect(&s, ".fab:not(.start)")[1]);
    s.assert_clean();
}

#[test]
fn without_a_side_bar_the_start_corner_is_24_px_from_the_edge() {
    let mut s = Session::new();
    s.open(PAGE, DESKTOP);
    flip(&s, "t-button-start");
    s.wait_for(".fab.start", 3000);
    // A full-screen shell has no navigation: the corner takes no room for a bar beside it.
    let _: bool = s.eval("(document.querySelector('.shell').classList.add('full-screen'), true)");
    s.wait_until(
        "document.querySelector('.fab').getBoundingClientRect().left < 100",
        3000,
    );
    let at = rect(&s, ".fab");
    assert!(close(at[0], 24.0), "{at:?}");
    s.assert_clean();
}

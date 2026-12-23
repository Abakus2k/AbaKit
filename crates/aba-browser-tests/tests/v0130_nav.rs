//! 0.13.0: the settings entry, at most five places in a phone's bar and icons on server pages. The
//! gallery's page `/flows/nav-places` is an `AppFrame` with nine entries and long German words;
//! `/maud/v0130-nav` is the maud shell with the same nine. The settings entry stands in the middle
//! of both lists and is drawn last.

use aba_browser_tests::{Session, View, js_string};

const PAGE: &str = "/flows/nav-places";

const TABS: [&str; 5] = ["Übersicht", "Wochenplan", "Einkäufe", "Rezepte", "Mehr"];

const MORE: [&str; 5] = [
    "Haushaltsbuch",
    "Vorratskammer",
    "Gesundheit",
    "Auswertungen",
    "Einstellungen",
];

/// The words of the entries and of the More tab that are on screen, in the order of the page.
fn shown(s: &Session) -> Vec<String> {
    s.eval(
        "[...document.querySelectorAll('.nav-list > li > a.nav-link, \
         .nav-list > li > details > summary.nav-link')]\
         .filter(a => a.checkVisibility()).map(a => a.textContent.trim())",
    )
}

/// The words of the lines of the More list.
fn lines(s: &Session) -> Vec<String> {
    s.eval("[...document.querySelectorAll('.nav-more-list a')].map(a => a.textContent.trim())")
}

/// `left, top, right, bottom` of every tab of the bar, rounded.
fn tab_boxes(s: &Session) -> Vec<[i32; 4]> {
    s.eval(
        "[...document.querySelectorAll('.nav-list > li > a.nav-link, \
         .nav-list > li > details > summary.nav-link')].filter(a => a.checkVisibility())\
         .map(a => { const r = a.getBoundingClientRect(); \
         return [r.left, r.top, r.right, r.bottom].map(Math.round); })",
    )
}

/// Five tabs with the words `names`, each at least 44 px high and inside the window, no sideways
/// scroll and no broken word.
#[track_caller]
fn assert_five_tabs(s: &Session, names: &[&str], what: &str) {
    assert_eq!(shown(s), names, "{what}");
    let width: i32 = s.eval("window.innerWidth");
    for [left, top, right, bottom] in tab_boxes(s) {
        assert!(
            bottom - top >= 44,
            "{what}: a tab is {} px high",
            bottom - top
        );
        assert!(
            left >= 0 && right <= width,
            "{what}: a tab from {left} to {right}"
        );
    }
    s.assert_no_overflow();
    let broken = s.broken_words(".nav-list .nav-label");
    assert!(broken.is_empty(), "{what}: broken words {broken:?}");
}

/// The widest system fonts there are (a Linux desktop's DejaVu Sans, Verdana here) on the page.
fn wide_font(s: &Session) {
    s.eval::<bool>(
        "(() => { const css = new CSSStyleSheet(); \
         css.replaceSync('* { font-family: \"DejaVu Sans\", Verdana, sans-serif !important; }'); \
         document.adoptedStyleSheets = [...document.adoptedStyleSheets, css]; return true; })()",
    );
}

/// The legible look, as `LegibilitySwitch` sets it on `<html>`.
fn legible(s: &Session) {
    s.eval::<bool>("(() => { document.documentElement.classList.add('legible'); return true; })()");
}

/// Opens the More list.
fn open_more(s: &Session) {
    s.click(".nav-more-menu > summary");
    s.wait_until("document.querySelector('.nav-more-menu').open", 3_000);
}

/// The More list stands inside the window, above the bar.
#[track_caller]
fn assert_list_in_view(s: &Session) {
    let (left, top, right, bottom, bar, width): (f64, f64, f64, f64, f64, f64) = s.eval(
        "(() => { const l = document.querySelector('.nav-more-list').getBoundingClientRect(); \
         const bar = document.querySelector('.nav').getBoundingClientRect(); \
         return [l.left, l.top, l.right, l.bottom, bar.top, window.innerWidth]; })()",
    );
    assert!(
        left >= 0.0 && top >= 0.0 && right <= width && bottom <= bar,
        "the list is at {left},{top} to {right},{bottom}, the bar at {bar}, the window {width} wide"
    );
}

#[test]
fn a_phone_keeps_five_places_with_long_words() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::phone()] {
        s.open(PAGE, view);
        assert_five_tabs(&s, &TABS, "plain");
        legible(&s);
        assert_five_tabs(&s, &TABS, "legible");
        wide_font(&s);
        assert_five_tabs(&s, &TABS, "a wide font");
        open_more(&s);
        assert_eq!(lines(&s), MORE);
        assert_eq!(
            s.attr(".nav-more-list li:last-child a", "href").as_deref(),
            Some("/settings")
        );
        assert_list_in_view(&s);
        let broken = s.broken_words(".nav-more-list .nav-label");
        assert!(broken.is_empty(), "broken words {broken:?}");
        s.assert_no_overflow();
        s.screenshot(&format!("nav-places-{}", view.width));
        s.assert_clean();
    }
}

#[test]
fn the_current_place_is_marked_on_its_line_and_the_more_tab() {
    let mut s = Session::new();
    s.open(PAGE, View::small_phone());
    let tabs = tab_boxes(&s);
    assert_eq!(
        s.text(".nav-list > li:not(.nav-extra) > a[aria-current='page']"),
        "Übersicht"
    );
    assert_eq!(s.attr(".nav-more-menu > summary", "aria-current"), None);
    open_more(&s);
    s.click(".nav-more-list a[href*='p=vorrat']");
    s.wait_until("location.search.includes('p=vorrat')", 5_000);
    s.wait_until(
        "document.querySelector('.nav-more-menu > summary').getAttribute('aria-current') === 'true'",
        3_000,
    );
    assert_eq!(
        s.text(".nav-more-list a[aria-current='page']"),
        "Vorratskammer"
    );
    assert_eq!(
        s.count(".nav-list > li:not(.nav-extra) > a[aria-current]"),
        0
    );
    assert_eq!(tab_boxes(&s), tabs, "the mark moved a tab");
    // The settings entry, the last line behind More.
    s.open(&format!("{PAGE}?p=settings"), View::small_phone());
    assert_eq!(
        s.text(".nav-more-list a[aria-current='page']"),
        "Einstellungen"
    );
    assert_eq!(
        s.attr(".nav-more-menu > summary", "aria-current")
            .as_deref(),
        Some("true")
    );
    assert_eq!(tab_boxes(&s), tabs, "the mark moved a tab");
    s.assert_clean();
}

#[test]
fn a_wide_screen_lists_all_nine_with_settings_last_under_a_line() {
    let mut s = Session::new();
    s.open(PAGE, View::desktop());
    assert_eq!(
        shown(&s),
        [
            "Übersicht",
            "Wochenplan",
            "Einkäufe",
            "Rezepte",
            "Haushaltsbuch",
            "Vorratskammer",
            "Gesundheit",
            "Auswertungen",
            "Einstellungen"
        ]
    );
    assert!(!s.eval::<bool>("document.querySelector('.nav-more').checkVisibility()"));
    // The line stands right above the settings entry.
    let (line, last): (bool, String) = s.eval(
        "(() => { const li = [...document.querySelectorAll('.nav-list > li')]\
         .filter(e => e.checkVisibility()); \
         return [li.at(-2).classList.contains('nav-sep'), li.at(-1).textContent.trim()]; })()",
    );
    assert!(line, "no line above the settings entry");
    assert_eq!(last, "Einstellungen");
    s.assert_no_overflow();
    s.screenshot("nav-places-wide");
    s.assert_clean();
}

#[test]
fn a_language_switch_changes_the_settings_word_and_the_title() {
    let mut s = Session::new();
    s.open(&format!("{PAGE}?p=settings"), View::phone());
    s.wait_until("document.title === 'Einstellungen · Haushalt'", 3_000);
    s.click("#nav-language");
    s.wait_until("document.title === 'Settings · Haushalt'", 3_000);
    assert_eq!(s.text(".nav-more-list a[href='/settings']"), "Settings");
    assert_eq!(s.text(".nav-extra a[href='/settings']"), "Settings");
    assert_eq!(
        shown(&s),
        ["Overview", "Week plan", "Shopping", "Recipes", "More"]
    );
    s.assert_clean();
}

#[test]
fn a_long_more_list_stays_on_a_low_screen_and_scrolls() {
    let mut s = Session::new();
    // A phone on its side.
    let low = View {
        height: 360,
        ..View::new(640)
    };
    s.open(&format!("{PAGE}?many=1"), low);
    open_more(&s);
    assert_eq!(lines(&s).len(), 13, "{:?}", lines(&s));
    assert_eq!(lines(&s).last().map(String::as_str), Some("Einstellungen"));
    assert_list_in_view(&s);
    // The last line is reached: the list scrolls by itself.
    s.focus(".nav-more-list li:last-child a");
    let inside: bool = s.eval(
        "(() => { const l = document.querySelector('.nav-more-list').getBoundingClientRect(); \
         const a = document.querySelector('.nav-more-list li:last-child a').getBoundingClientRect(); \
         return a.top >= l.top && a.bottom <= l.bottom && a.top >= 0; })()",
    );
    assert!(inside, "the last line is not in view");
    s.screenshot("nav-places-low");
    s.assert_clean();
}

#[test]
fn forced_colours_underline_the_more_tab_while_it_holds_the_current_entry() {
    let mut s = Session::new();
    let underline = "getComputedStyle(document.querySelector('.nav-more-menu > summary'))\
                     .textDecorationLine";
    s.open(&format!("{PAGE}?p=haushalt"), View::small_phone());
    s.forced_colors(true);
    assert_eq!(s.eval::<String>(underline), "underline");
    assert_five_tabs(&s, &TABS, "forced colours");
    s.open(&format!("{PAGE}?p=rezepte"), View::small_phone());
    assert_eq!(s.eval::<String>(underline), "none");
    s.assert_clean();
}

#[test]
fn a_server_page_draws_the_same_navigation_with_icons() {
    let mut s = Session::new();
    let at = "/maud/v0130-nav?at=/haushalt";
    s.open_page(at, View::small_phone());
    assert_five_tabs(&s, &TABS, "maud");
    wide_font(&s);
    assert_five_tabs(&s, &TABS, "maud, a wide font");
    // Every tab and the More tab has its sign.
    assert_eq!(
        s.eval::<usize>(
            "[...document.querySelectorAll('.nav-list > li > a.nav-link, \
             .nav-list > li > details > summary.nav-link')]\
             .filter(a => a.checkVisibility() && a.querySelector('svg.icon')).length"
        ),
        5
    );
    assert_eq!(
        s.attr(".nav-more-menu > summary", "aria-current")
            .as_deref(),
        Some("true")
    );
    open_more(&s);
    assert_eq!(lines(&s), MORE);
    assert_eq!(
        s.text(".nav-more-list a[aria-current='page']"),
        "Haushaltsbuch"
    );
    assert_list_in_view(&s);
    s.screenshot("nav-places-maud");
    s.assert_clean();
    // The page's language decides the word, also of the settings entry.
    s.open_page(at, View::desktop().lang("en"));
    assert_eq!(shown(&s).last().map(String::as_str), Some("Settings"));
    assert_eq!(shown(&s).len(), 9);
    let brand = js_string(".brand svg.icon");
    assert!(s.eval::<bool>(&format!(
        "document.querySelector({brand}).checkVisibility()"
    )));
    s.assert_clean();
}

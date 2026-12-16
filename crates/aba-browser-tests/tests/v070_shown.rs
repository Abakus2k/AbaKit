//! The browser tests of the 0.7.0 additions that show values: a progress bar whose maximum is a
//! signal, plain chips with a highlighted set, and a disclosure whose count says what it counts.
//! The gallery page (`/widgets/shown-values`) and its maud twin (`/maud/shown-values`) in headless
//! Chrome under the production CSP: clean and without overflow at 320, 390 and 1280 px, light and
//! dark, the live markup against the contract's fixtures, then the behaviour (the bar follows its
//! maximum without being drawn again; the badge's accessible name in both languages). Each test
//! fails without the change it covers.

use aba_browser_tests::{Session, View, js_string};

/// A phone in English: the texts of the fixtures.
const EN: View = View::phone().lang("en");
/// A phone in German.
const DE: View = View::phone().lang("de");

/// What the browser holds at `selector`, against the contract's fixture `name`.
fn same_as_fixture(s: &Session, selector: &str, name: &str) {
    aba_contract::assert_fixture(name, &s.outer_html(selector));
}

/// The state `name` of the page and `rest` inside it: `[data-state='name'] rest`.
fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

/// A computed style property of the first element at `selector`.
fn style(s: &Session, selector: &str, property: &str) -> String {
    s.eval(&format!(
        "getComputedStyle(document.querySelector({})).getPropertyValue({})",
        js_string(selector),
        js_string(property),
    ))
}

/// The box of the first element at `selector`: [x, y, width, height].
fn bounds(s: &Session, selector: &str) -> Vec<f64> {
    s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); \
         return [r.x, r.y, r.width, r.height]; }})()",
        js_string(selector)
    ))
}

#[test]
fn the_progress_bar_follows_its_maximum_without_being_drawn_again() {
    let mut s = Session::new();
    s.check_page("/widgets/shown-values");
    s.open("/widgets/shown-values", EN);
    let bar = at("xp-bar", "progress");
    assert_eq!(s.attr(&bar, "max").as_deref(), Some("250"));
    assert_eq!(s.attr(&bar, "value").as_deref(), Some("40"));
    // Mark the very element: a bar that was drawn again would lose the mark.
    let _: bool = s.eval(&format!(
        "(document.querySelector({}).dataset.same = 'yes', true)",
        js_string(&bar)
    ));
    s.click("#level-up");
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('max') === '500'",
            js_string(&bar)
        ),
        10_000,
    );
    assert_eq!(s.text(&at("xp-bar", ".progress-label")), "Level 2");
    assert_eq!(s.text(&at("xp-bar", ".progress-value")), "40 of 500");
    assert_eq!(
        s.attr(&bar, "data-same").as_deref(),
        Some("yes"),
        "the bar was drawn again"
    );
    // The bar's own text follows the value too, and the screen reader gets it as its value text.
    s.click("#add-points");
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('value') === '140'",
            js_string(&bar)
        ),
        10_000,
    );
    assert_eq!(
        s.attr(&bar, "aria-valuetext").as_deref(),
        Some("140 of 500")
    );
    assert_eq!(s.attr(&bar, "data-same").as_deref(), Some("yes"));
    // The meter's range follows the same signal.
    assert_eq!(
        s.attr(&at("meter-max-signal", "meter"), "max").as_deref(),
        Some("500")
    );
    s.assert_clean();
}

#[test]
fn highlighted_chips_stand_out_by_more_than_colour_and_say_so() {
    let mut s = Session::new();
    s.open("/widgets/shown-values", EN);
    same_as_fixture(
        &s,
        &at("chips-highlighted", "> .chips"),
        "widgets/chips-highlighted",
    );
    check_chips(&s);
    // The built-in word in the page's language when the app names none.
    assert_eq!(
        s.text(&at(
            "chips-highlighted-built-in",
            ".chip.highlighted .sr-only"
        )),
        "highlighted"
    );
    s.open("/widgets/shown-values", DE);
    assert_eq!(
        s.text(&at(
            "chips-highlighted-built-in",
            ".chip.highlighted .sr-only"
        )),
        "hervorgehoben"
    );
    s.assert_clean();
}

/// The highlighted chip differs from a plain one in its weight and its ring, not in colour alone,
/// and its extra word takes no room.
fn check_chips(s: &Session) {
    let on = at("chips-highlighted", ".chip.highlighted");
    let off = at("chips-highlighted", ".chip:not(.highlighted)");
    assert_ne!(
        style(s, &on, "font-weight"),
        style(s, &off, "font-weight"),
        "the weight"
    );
    assert_ne!(
        style(s, &on, "box-shadow"),
        style(s, &off, "box-shadow"),
        "the ring"
    );
    let word = bounds(s, &at("chips-highlighted", ".chip.highlighted .sr-only"));
    assert!(word[2] <= 1.0 && word[3] <= 1.0, "{word:?}");
    // The chip is read with its word: "Chest primary".
    let names: Vec<String> = s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => e.textContent)",
        js_string(&at("chips-highlighted", ".chip"))
    ));
    assert_eq!(names, ["Chest primary", "Triceps", "Shoulders"]);
}

#[test]
fn the_count_badge_has_an_accessible_name_in_both_languages() {
    let mut s = Session::new();
    s.open("/widgets/shown-values", EN);
    same_as_fixture(
        &s,
        &at("disclosure-count-label", "> details"),
        "widgets/disclosure-count-label",
    );
    let summary = at("disclosure-count-label", "summary");
    // "2 active filters", not a bare "2" and not "2 2 active filters".
    assert_eq!(s.ax_of(&summary).name, "Filters 2 active filters");
    // The badge shows the number only.
    assert_eq!(
        s.eval::<String>(&format!(
            "(() => {{ const b = document.querySelector({}); \
             return b.querySelector('[aria-hidden]').textContent; }})()",
            js_string(&at("disclosure-count-label", ".badge"))
        )),
        "2"
    );
    // The app's text follows the count: one is singular.
    s.click("#clear-filters");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.includes('0 active filters')",
            js_string(&summary)
        ),
        10_000,
    );
    s.click("#add-filter");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.endsWith('1 active filter')",
            js_string(&summary)
        ),
        10_000,
    );
    assert_eq!(s.ax_of(&summary).name, "Filters 1 active filter");
    s.open("/widgets/shown-values", DE);
    assert_eq!(
        s.ax_of(&at("disclosure-count-label", "summary")).name,
        "Filters 2 aktive Filter"
    );
    s.assert_clean();
}

#[test]
fn the_maud_twins_match_the_fixtures_and_name_the_count() {
    let mut s = Session::new();
    let mut views = View::all();
    views.push(EN);
    for view in views {
        s.open_page("/maud/shown-values", view);
        s.assert_clean();
        s.assert_no_overflow();
        assert!(s.exists("main#main h1"), "no h1");
        s.screenshot(&format!("maud-shown-values-{}", view.slug()));
    }
    s.open_page("/maud/shown-values", EN);
    same_as_fixture(
        &s,
        &at("chips-highlighted", "> .chips"),
        "widgets/chips-highlighted",
    );
    same_as_fixture(
        &s,
        &at("disclosure-count-label", "> details"),
        "widgets/disclosure-count-label",
    );
    check_chips(&s);
    assert_eq!(
        s.ax_of(&at("disclosure-count-label", "summary")).name,
        "Filters 2 active filters"
    );
    assert_eq!(
        s.ax_of(&at("disclosure-count-label-one", "summary")).name,
        "Filters 1 active filter"
    );
    s.open_page("/maud/shown-values", DE);
    assert_eq!(
        s.ax_of(&at("disclosure-count-label", "summary")).name,
        "Filters 2 aktive Filter"
    );
    assert_eq!(
        s.text(&at(
            "chips-highlighted-built-in",
            ".chip.highlighted .sr-only"
        )),
        "hervorgehoben"
    );
    s.assert_clean();
}

//! The fixes of 0.5.2: the focus never ends under the phone's tab bar (WCAG 2.4.11), a radio
//! option with its own spoken words and a quiet chosen state (both twins), a radio group in a
//! stack of fields, a flash notice that folds its own height, badges that keep their words, the
//! eyebrow's link as a tap target, and the harness (a screenshot keeps the view, a click through a
//! switch's track, a clean check that skips only a named failed load). Each test fails without
//! its fix.

use std::panic::{AssertUnwindSafe, catch_unwind};

use aba_browser_tests::{Session, View, js_string};

/// The panic text of `f`, or `None` when it did not panic.
fn panic_text(f: impl FnOnce()) -> Option<String> {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result = catch_unwind(AssertUnwindSafe(f));
    std::panic::set_hook(hook);
    result.err().map(|e| {
        e.downcast_ref::<String>()
            .cloned()
            .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default()
    })
}

/// `[left, top, width, height]` of the first element matching `selector`.
fn rect(s: &Session, selector: &str) -> [f64; 4] {
    s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); \
         return [r.left, r.top, r.width, r.height]; }})()",
        js_string(selector)
    ))
}

/// The computed background colour of the first element matching `selector`.
fn background(s: &Session, selector: &str) -> String {
    s.eval(&format!(
        "getComputedStyle(document.querySelector({})).backgroundColor",
        js_string(selector)
    ))
}

/// The colour `value` (a token, `var(--primary)`) as the page computes a background in it.
fn colour(s: &Session, value: &str) -> String {
    s.eval(&format!(
        "(() => {{ const p = document.createElement('div'); p.style.background = {}; \
         document.body.append(p); const c = getComputedStyle(p).backgroundColor; p.remove(); \
         return c; }})()",
        js_string(value)
    ))
}

// ---- the focus and the tab bar (WCAG 2.4.11) --------------------------------------------------

/// Where the focused element ends for the test: its box's bottom, but for a text area the bottom
/// of its first line (the line with the caret). Chrome scrolls a text area that gets the focus
/// only until the caret's line is in view, not its whole box; with the kit's scroll padding that
/// line ends above the bar, so the text area is never hidden (WCAG 2.4.11 asks that a focused
/// control is not entirely hidden) and the person sees where they type.
const FOCUSED_JS: &str = "(() => { const e = document.activeElement; const r = e.getBoundingClientRect(); \
     const bar = document.querySelector('.nav').getBoundingClientRect(); \
     let end = r.bottom; \
     if (e.tagName === 'TEXTAREA') { const c = getComputedStyle(e); \
       end = r.top + parseFloat(c.borderTopWidth) + parseFloat(c.paddingTop) + parseFloat(c.lineHeight); } \
     return [!!e.closest('main'), e.matches('#long-form button[type=submit]'), \
     e.id || e.name || e.tagName.toLowerCase(), end, r.top, bar.top, innerHeight]; })()";

/// Tabs through the page from its start until the form's send button has had the focus; every
/// focused element outside the tab bar ends above the bar (a text area: its caret's line) and
/// starts inside the window. The number of stops in the page's main.
fn tab_through_above_the_bar(s: &Session, at: &str) -> usize {
    let _: bool =
        s.eval("(document.activeElement && document.activeElement.blur(), scrollTo(0, 0), true)");
    let mut stops = 0;
    for _ in 0..80 {
        s.press("Tab");
        let (in_main, done, id, bottom, top, bar_top, height): (
            bool,
            bool,
            String,
            f64,
            f64,
            f64,
            f64,
        ) = s.eval(FOCUSED_JS);
        if !in_main {
            continue;
        }
        stops += 1;
        assert!(
            bar_top < height,
            "the tab bar is not at the bottom of the window at {at}: {bar_top} of {height}"
        );
        assert!(
            bottom <= bar_top + 0.5,
            "Tab stop {stops} ({id}) ends under the tab bar at {at}: its bottom {bottom}, the bar's top {bar_top}"
        );
        assert!(
            top >= -0.5,
            "Tab stop {stops} ({id}) starts above the window at {at}: {top}"
        );
        if done {
            return stops;
        }
    }
    panic!("the send button never got the focus at {at} ({stops} stops in main)");
}

#[test]
fn every_tab_stop_of_a_long_form_ends_above_the_tab_bar() {
    let mut s = Session::new();
    for view in [
        View::phone(),
        View::small_phone().dark(),
        View::new(390).height(640),
    ] {
        let at = view.slug();
        s.open_page("/maud/patch-long-form", view.lang("en"));
        // 8 + 1 + 1 + 1 (the radio row, one stop) + 1 + 8 + 1 + 4 fields, then the button.
        let stops = tab_through_above_the_bar(&s, &at);
        assert!(stops >= 25, "only {stops} stops in the form at {at}");
        s.screenshot(&format!("long-form-{at}"));
        s.assert_clean();
    }
    // From 900 px the navigation is a side bar: the page has no padding for it.
    s.open_page("/maud/patch-long-form", View::desktop().lang("en"));
    let padding: String = s.eval("getComputedStyle(document.documentElement).scrollPaddingBottom");
    assert!(
        padding == "0px" || padding == "auto",
        "a padding without a bar: {padding}"
    );
    s.assert_clean();
}

// ---- the focus and the discard bar (the one review of 0.5.2) -----------------------------------

/// The focused element against the discard bar and the tab bar: [in the discard bar, a field of
/// the editor, its id, its bottom, its top, the discard bar holds the point at its centre, the
/// discard bar's top (-1 without one), the top of the tab bar fixed over the bottom (the
/// window's height from 900 px, where the navigation is a side bar)].
const FOCUSED_IN_EDITOR_JS: &str = "(() => { const e = document.activeElement; const r = e.getBoundingClientRect(); \
     const bar = document.querySelector('.discard-bar'); const nav = document.querySelector('.nav'); \
     const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2); \
     return [!!e.closest('.discard-bar'), e.matches('form.editor input'), e.id || e.tagName.toLowerCase(), \
     r.bottom, r.top, !!(hit && hit.closest('.discard-bar')), bar ? bar.getBoundingClientRect().top : -1, \
     nav && getComputedStyle(nav).position === 'fixed' ? nav.getBoundingClientRect().top : innerHeight]; })()";

/// Whether `--discard-h` on `<html>` is the discard bar's height (rounded up), as aba-ui's
/// DiscardBar writes it for the theme's scroll padding.
const BAR_HEIGHT_WRITTEN_JS: &str = "(() => { const bar = document.querySelector('.discard-bar'); \
     return !!bar && document.documentElement.style.getPropertyValue('--discard-h') === \
     Math.ceil(bar.getBoundingClientRect().height) + 'px'; })()";

/// Starting at the editor's first field, tabs through its fields until the focus is in the
/// discard bar; every field ends above the discard bar and the tab bar, starts inside the window,
/// and the point at its centre is its own, not the bar's. The number of fields passed.
fn tab_through_the_editor(s: &Session, at: &str) -> usize {
    s.focus("form.editor input");
    let mut stops = 1;
    for _ in 0..60 {
        s.press("Tab");
        let (in_bar, field, id, bottom, top, covered, bar_top, tab_bar_top): (
            bool,
            bool,
            String,
            f64,
            f64,
            bool,
            f64,
            f64,
        ) = s.eval(FOCUSED_IN_EDITOR_JS);
        if in_bar {
            return stops;
        }
        if !field {
            continue;
        }
        stops += 1;
        assert!(bar_top >= 0.0, "no discard bar at {at}");
        assert!(
            bottom <= bar_top + 0.5 && !covered,
            "field {stops} ({id}) ends behind the discard bar at {at}: its bottom {bottom}, the \
             bar's top {bar_top}, its centre covered: {covered}"
        );
        assert!(
            bottom <= tab_bar_top + 0.5,
            "field {stops} ({id}) ends under the tab bar at {at}: {bottom} against {tab_bar_top}"
        );
        assert!(
            top >= -0.5,
            "field {stops} ({id}) starts above the window at {at}: {top}"
        );
    }
    panic!("the focus never reached the discard bar at {at} ({stops} fields)");
}

#[test]
fn every_field_of_a_long_editor_ends_above_its_discard_bar() {
    let mut s = Session::new();
    for (view, high) in [
        (View::phone().lang("en"), 800),
        (View::new(390).height(640).lang("en"), 640),
        (View::small_phone().dark(), 800),
        (View::desktop().lang("en"), 800),
    ] {
        let at = format!("{}-{high}", view.slug());
        s.open("/flows/editor-long", view);
        assert!(!s.exists(".discard-bar"), "a clean form has no bar at {at}");
        // A change shows the bar; its height goes to --discard-h.
        s.focus("form.editor input");
        s.type_text("x");
        s.wait_for(".discard-bar", 3_000);
        s.wait_until(BAR_HEIGHT_WRITTEN_JS, 3_000);
        let fields = tab_through_the_editor(&s, &at);
        assert_eq!(fields, 20, "fields passed at {at}");
        s.screenshot(&format!("editor-long-{at}"));
        // A link that leaves is held back: the bar asks and is taller, and the padding follows.
        let one_line = rect(&s, ".discard-bar")[3];
        s.click(".nav a[href='/flows/editor-long?tab=lists']");
        s.wait_for(".discard-bar .discard-ask", 3_000);
        s.wait_until(BAR_HEIGHT_WRITTEN_JS, 3_000);
        let asking = rect(&s, ".discard-bar")[3];
        assert!(
            asking > one_line + 10.0,
            "the asking bar is not taller at {at}: {asking} against {one_line}"
        );
        let _: bool = s.eval("(scrollTo(0, 0), true)");
        assert_eq!(tab_through_the_editor(&s, &at), 20, "asking, at {at}");
        s.screenshot(&format!("editor-long-asking-{at}"));
        // Discard follows the link (a tab of the same page): the bar goes, and so does its
        // height on <html>.
        s.click(".discard-bar button[type='button']");
        s.wait_until("location.search.includes('tab=lists')", 5_000);
        s.wait_until(
            "!document.querySelector('.discard-bar') && \
             !document.documentElement.hasAttribute('style')",
            3_000,
        );
        s.assert_clean();
    }
}

// ---- a radio option with its own words, quiet when chosen (T59) --------------------------------

/// The quiet option of the row `row` (its first card) is chosen and drawn quiet: the quieter
/// surface, not the primary fill an answer gets; then choosing "3" fills that card with the
/// primary colour and the quiet one is a plain card again.
fn assert_quiet_then_answer(s: &mut Session, row: &str, at: &str) {
    let first = format!("{row} .radio-card:nth-of-type(1)");
    let third = format!("{row} .radio-card:nth-of-type(4)");
    assert!(
        s.eval::<bool>(&format!(
            "document.querySelector({}).checked",
            js_string(&format!("{first} input"))
        )),
        "the quiet option is chosen at {at}"
    );
    let surface_2 = colour(s, "var(--surface-2)");
    let primary = colour(s, "var(--primary)");
    let surface = colour(s, "var(--surface)");
    assert_eq!(
        background(s, &first),
        surface_2,
        "the chosen quiet option is the quieter surface at {at}"
    );
    assert_ne!(surface_2, primary);
    // Its edge is twice a card's: a shape, not only a colour.
    let shadow: String = s.eval(&format!(
        "getComputedStyle(document.querySelector({})).boxShadow",
        js_string(&first)
    ));
    assert!(shadow.contains("inset"), "no inset edge at {at}: {shadow}");
    // The app's class is on "3".
    assert!(
        s.attr(&third, "class")
            .is_some_and(|c| c.split(' ').any(|c| c == "marked")),
        "the app's class at {at}"
    );
    // An answer is filled with the primary colour; the quiet option is a plain card again.
    s.click(&format!("{third} input"));
    s.wait_until(
        &format!(
            "document.querySelector({}).checked",
            js_string(&format!("{third} input"))
        ),
        2_000,
    );
    assert_eq!(background(s, &third), primary, "a chosen answer at {at}");
    assert_eq!(
        background(s, &first),
        surface,
        "the quiet option not chosen at {at}"
    );
    s.click(&format!("{first} input"));
    s.wait_until(
        &format!(
            "document.querySelector({}).checked",
            js_string(&format!("{first} input"))
        ),
        2_000,
    );
    assert_eq!(background(s, &first), surface_2, "chosen again at {at}");
}

/// The quiet option of the row `row` (its input without a value) is a radio named "no entry",
/// not by its dash; "1" is named by its title and hint.
fn assert_spoken(s: &Session, row: &str, at: &str) {
    let quiet = s.ax_of(&format!("{row} input[value='']"));
    assert_eq!(
        (quiet.role.as_str(), quiet.name.trim()),
        ("radio", "no entry"),
        "the quiet option's name at {at}"
    );
    let one = s.ax_of(&format!("{row} input[value='1']"));
    assert!(
        one.name.contains('1') && one.name.contains("low"),
        "an option without its own words is named by its title and hint at {at}: {:?}",
        one.name
    );
}

#[test]
fn a_quiet_option_is_read_in_its_own_words_and_not_filled_like_an_answer_in_both_twins() {
    let mut s = Session::new();
    for view in [View::phone(), View::small_phone().dark()] {
        let at = view.slug();
        // Leptos.
        s.open("/widgets/choice-rating-radio", view);
        let row = "[data-state='radio-group-quiet'] .radio-group.inline";
        assert_spoken(&s, row, &at);
        assert_quiet_then_answer(&mut s, row, &format!("leptos {at}"));
        assert_eq!(
            s.text("#sleep-quiet-chosen"),
            "",
            "the quiet value is chosen again"
        );
        s.assert_ax("radio", "No plan chosen yet");
        s.assert_no_overflow();
        s.screenshot(&format!("radio-quiet-leptos-{at}"));
        s.assert_clean();

        // maud, in a form that posts.
        s.open_page("/maud/patch-radio-quiet", view.lang("en"));
        let row = "[data-state='radio-quiet-form'] fieldset:nth-of-type(1)";
        assert_spoken(&s, row, &at);
        assert_quiet_then_answer(&mut s, row, &format!("maud {at}"));
        // The card of a new day: every option of the card on "no entry", none filled.
        let card = "[data-state='radio-quiet-card'] .radio-card:nth-of-type(1)";
        assert_eq!(background(&s, card), colour(&s, "var(--surface-2)"));
        let stacked = "[data-state='radio-quiet-stacked'] .radio-card:nth-of-type(1)";
        assert_eq!(background(&s, stacked), colour(&s, "var(--surface-2)"));
        s.assert_ax("radio", "No plan chosen yet");
        s.assert_no_overflow();
        s.screenshot(&format!("radio-quiet-maud-{at}"));
        s.assert_clean();
    }
    // The form sends the quiet option's empty value like any other.
    s.open_page("/maud/patch-radio-quiet", View::phone().lang("en"));
    s.click("[data-state='radio-quiet-form'] button[type=submit]");
    s.wait_posted(&["sleep=", "mood=2"]);
    s.assert_clean();
}

// ---- a radio group in a stack of fields --------------------------------------------------------

#[test]
fn a_radio_group_keeps_12_px_from_the_fields_around_it_in_a_stack() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::desktop().dark()] {
        let at = view.slug();
        s.open_page("/maud/patch-blocks", view.lang("en"));
        // [top, bottom] of each child of the stack: text, radio row, number, radio row.
        let boxes: Vec<[f64; 2]> = s.eval(
            "[...document.querySelector(\"[data-state='stack-mixed'] .fields\").children]\
             .map(e => { const r = e.getBoundingClientRect(); return [r.top, r.bottom]; })",
        );
        assert_eq!(boxes.len(), 4, "{boxes:?}");
        for pair in boxes.windows(2) {
            let gap = pair[1][0] - pair[0][1];
            assert!(
                (gap - 12.0).abs() < 0.5,
                "{gap} px between two stacked fields at {at} (a radio group after a text field \
                 sat 0 px under it before 0.5.2): {boxes:?}"
            );
        }
        s.assert_clean();
    }
}

// ---- the flash notice's fold ------------------------------------------------------------------

#[test]
fn a_flash_notice_folds_from_its_own_height() {
    let mut s = Session::new();
    s.open_page("/maud/patch-blocks", View::phone().lang("en"));
    let notice = "[data-state='flash'] .notice.flash";
    // The fold's animation, held: 3 s wait, 0.6 s of which 40 % fade, then the fold.
    let height_at = |s: &Session, ms: f64| -> f64 {
        s.eval(&format!(
            "(() => {{ const n = document.querySelector({}); \
             const a = n.getAnimations().find(a => a.animationName === 'aba-notice-fold'); \
             a.pause(); a.currentTime = {ms}; return n.getBoundingClientRect().height; }})()",
            js_string(notice)
        ))
    };
    let full = height_at(&s, 0.0);
    assert!(full > 30.0, "the notice is shown: {full}");
    // The fade (the first 40 %): only the padding and the edge begin to go (as in 0.5.0).
    let faded = height_at(&s, 3240.0);
    assert!(
        faded > full * 0.85,
        "the fade keeps most of the height: {faded} of {full}"
    );
    // Halfway through the fold (ease-in: about a third of the way) the notice is clearly lower,
    // and near its end almost gone: it folds from its own height. Folding max-height from 20rem
    // kept all but the shrinking padding here (about three quarters at halfway, more than half
    // at nine tenths) and dropped the rest in the last 40 ms.
    let half = height_at(&s, 3420.0);
    assert!(
        half < full * 0.65 && half > full * 0.3,
        "halfway through the fold the notice is {half} px of {full}"
    );
    let late = height_at(&s, 3564.0);
    assert!(
        late < full * 0.25,
        "at nine tenths of the fold the notice is still {late} px of {full}"
    );
    let end = height_at(&s, 3600.0);
    assert!(end < 0.5, "folded away: {end}");
    s.assert_clean();
}

// ---- badges ----------------------------------------------------------------------------------

#[test]
fn badges_beside_a_long_text_in_a_flex_row_keep_their_words_whole() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::new(360).dark(), View::phone()] {
        let at = view.slug();
        s.open_page("/maud/patch-blocks", view);
        // "Supersatz" broke in the middle at 320 px before 0.5.2 (the group shrank to a letter).
        let broken = s.broken_words("[data-state='badges-row'] .badges");
        assert!(broken.is_empty(), "words broken at {at}: {broken:?}");
        // A word longer than the phone is cut at the badge's edge: the page keeps its width.
        let badge = rect(&s, "[data-state='badge-long'] .badge");
        let state = rect(&s, "[data-state='badge-long']");
        assert!(
            badge[0] + badge[2] <= state[0] + state[2] + 0.5,
            "the long badge sticks out at {at}: {badge:?} in {state:?}"
        );
        s.assert_no_overflow();
        s.screenshot(&format!("badges-{at}"));
        s.assert_clean();
    }
}

// ---- the eyebrow's link -----------------------------------------------------------------------

#[test]
fn the_way_back_in_the_eyebrow_is_a_44_px_target() {
    let mut s = Session::new();
    s.open_page("/maud/patch-blocks", View::small_phone().lang("en"));
    let link = rect(&s, "#eyebrow-back");
    assert!(
        link[2] >= 44.0 - 0.5 && link[3] >= 44.0 - 0.5,
        "the eyebrow's link is {} by {} px",
        link[2],
        link[3]
    );
    // Its text stays where the line starts, and the heading keeps its place under the line.
    let line = rect(&s, "[data-state='eyebrow-link'] .eyebrow");
    let text: f64 = s.eval(
        "(() => { const r = document.createRange(); \
         r.selectNodeContents(document.querySelector('#eyebrow-back')); \
         return r.getBoundingClientRect().left; })()",
    );
    assert!(
        (text - line[0]).abs() < 1.0,
        "the text moved: {text} against the line's {}",
        line[0]
    );
    assert!(line[3] < 34.0, "the line grew to {} px", line[3]);
    s.assert_clean();
}

// ---- the harness ------------------------------------------------------------------------------

#[test]
fn a_screenshot_keeps_the_view() {
    let mut s = Session::new();
    s.open_page("/maud/patch-blocks", View::small_phone().lang("en"));
    s.screenshot("before");
    // chromiumoxide's whole-page capture clears the emulated size (the page was 1264 px wide
    // after one shot before 0.5.2).
    let size: (f64, f64) = s.eval("[innerWidth, innerHeight]");
    assert_eq!(size, (320.0, 800.0), "the view after a screenshot");
    let nav: String = s.eval("getComputedStyle(document.querySelector('.nav')).position");
    assert_eq!(nav, "fixed", "the phone's tab bar after a screenshot");
    s.assert_clean();
}

#[test]
fn a_click_on_a_switch_reaches_its_input_through_its_track() {
    let mut s = Session::new();
    s.open_page("/maud/patch-blocks", View::phone().lang("en"));
    // The switch's track covers its input: a hit on the track inside the input's own label is a
    // click on the input (it was refused as covered before 0.5.2).
    s.click("#alarm");
    s.wait_until("document.querySelector('#alarm').checked", 2_000);
    s.click("#alarm");
    s.wait_until("!document.querySelector('#alarm').checked", 2_000);
    s.assert_clean();
}

#[test]
fn clean_except_loads_skips_only_a_failed_load_of_the_named_path() {
    let mut s = Session::new();
    s.open_page("/maud/patch-blocks", View::phone().lang("en"));
    // A test bed without the app's backend: the app's own data file is not there.
    let status: u16 = s.eval("fetch('/api/savefile.json').then(r => r.status)");
    assert_eq!(status, 404);
    for _ in 0..50 {
        if !s.problems().is_empty() {
            break;
        }
        s.sleep_ms(100);
    }
    assert!(
        panic_text(|| s.assert_clean()).is_some(),
        "the failed load is a problem"
    );
    s.assert_clean_except_loads(&["/api/savefile.json"]);
    let other = panic_text(|| s.assert_clean_except_loads(&["/api/other.json"]))
        .expect("a failed load of another path fails");
    assert!(other.contains("savefile"), "{other}");
    // A console error that names the same path is no failed load: it still fails (the plain
    // allow list lets it through).
    let _: bool = s.eval("(console.error('could not read /api/savefile.json'), true)");
    for _ in 0..50 {
        if s.problems().len() >= 2 {
            break;
        }
        s.sleep_ms(100);
    }
    let text = panic_text(|| s.assert_clean_except_loads(&["/api/savefile.json"]))
        .expect("the console error fails");
    assert!(text.contains("could not read"), "{text}");
    s.assert_clean_except(&["/api/savefile.json"]);
}

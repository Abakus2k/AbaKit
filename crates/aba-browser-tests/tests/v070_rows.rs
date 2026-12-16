//! 0.7.0: a row with a picture before its title and a row that is one target as a whole (a link
//! or a button). The maud page `/maud/blocks-row-targets` and the gallery's `rows-more` page, in
//! headless Chrome under the production CSP: no overflow in six views, the target at least 44 px
//! high and stretched over the whole row (the value and the padding hit it, the row's own
//! buttons do not), the keyboard (Tab, Enter, Space), the focus ring round the whole row, the
//! accessibility names, the picture beside the title and the second line, and the words a screen
//! reader hears after a link that opens a new tab, in both languages.

use aba_browser_tests::{Session, View, js_string};

/// A phone in English.
const EN: View = View::phone().lang("en");

const MAUD: &str = "/maud/blocks-row-targets";

/// The state `name` of the page and `rest` inside it.
fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

/// The box of the first element at `selector`: (left, top, width, height) in px.
fn rect(s: &Session, selector: &str) -> (f64, f64, f64, f64) {
    let r: Vec<f64> = s.eval(&format!(
        "(() => {{ const t = document.querySelector({}); t.scrollIntoView({{ block: 'center' }}); \
         const r = t.getBoundingClientRect(); \
         return [r.left, r.top, r.width, r.height]; }})()",
        js_string(selector)
    ));
    (r[0], r[1], r[2], r[3])
}

/// A computed style property of the first element at `selector` (or of its `pseudo` element).
fn style_of(s: &Session, selector: &str, pseudo: Option<&str>, property: &str) -> String {
    s.eval(&format!(
        "getComputedStyle(document.querySelector({}), {}).getPropertyValue({})",
        js_string(selector),
        pseudo.map_or("null".to_string(), js_string),
        js_string(property),
    ))
}

/// What is topmost at the point (`fx`, `fy`) of the first element at `selector` (fractions of its
/// box, from its left top corner), as the closest element matching `closest`, or "" when none.
fn hit(s: &Session, selector: &str, fx: f64, fy: f64, closest: &str) -> String {
    s.eval(&format!(
        "(() => {{ const t = document.querySelector({}); t.scrollIntoView({{ block: 'center' }}); \
         const r = t.getBoundingClientRect(); \
         const e = document.elementFromPoint(r.left + r.width * {fx}, r.top + r.height * {fy}); \
         const c = e && e.closest({}); \
         return c ? c.tagName.toLowerCase() + '.' + c.className : ''; }})()",
        js_string(selector),
        js_string(closest),
    ))
}

#[test]
fn the_maud_page_is_clean_in_every_view_and_a_row_does_not_burst_a_small_screen() {
    let mut s = Session::new();
    let mut views = View::all();
    views.push(EN);
    views.push(View::small_phone().lang("en"));
    views.push(View::desktop().dark().lang("en"));
    for view in views {
        s.open_page(MAUD, view);
        s.assert_clean();
        s.assert_no_overflow();
        assert!(s.exists("main#main h1"), "{MAUD} has no h1");
        s.screenshot(&format!("row-targets-{}", view.slug()));
    }
}

#[test]
fn the_picture_stands_beside_the_title_and_the_second_line() {
    let mut s = Session::new();
    s.open_page(MAUD, EN);
    let row = at("row-with-picture", "li.row:first-child");
    let (lead_l, lead_t, lead_w, lead_h) = rect(&s, &format!("{row} .row-lead"));
    let (title_l, title_t, _, title_h) = rect(&s, &format!("{row} .row-title"));
    let (_, meta_t, _, meta_h) = rect(&s, &format!("{row} .row-meta"));
    assert!(
        lead_l + lead_w <= title_l + 0.5,
        "the picture ends at {} where the title starts at {title_l}",
        lead_l + lead_w
    );
    assert!(
        title_l - (lead_l + lead_w) >= 8.0,
        "no gap between the picture and the title"
    );
    // The two text lines are one block under each other, the picture centred on both.
    assert!(
        meta_t >= title_t + title_h - 1.0,
        "the second line is under the title"
    );
    let text_mid = (title_t + meta_t + meta_h) / 2.0;
    let lead_mid = lead_t + lead_h / 2.0;
    assert!(
        (text_mid - lead_mid).abs() <= 2.0,
        "the picture is centred beside both lines: {lead_mid} against {text_mid}"
    );
    // A row without a value keeps its title on the picture's side, not under it.
    let plain = at("row-with-picture", "li.row:nth-child(2)");
    let (pl, _, pw, _) = rect(&s, &format!("{plain} .row-lead"));
    let (tl, _, _, _) = rect(&s, &format!("{plain} .row-title"));
    assert!(pl + pw <= tl + 0.5, "the title is beside the picture");
    // The picture is no link and no control; a row without a target stays a div.
    assert_eq!(s.count(&at("row-with-picture", ":is(a, button)")), 0);
    assert_eq!(s.count(&at("row-with-picture", "div.row-main")), 2);
}

#[test]
fn a_row_link_is_one_44_px_target_over_the_whole_row() {
    let mut s = Session::new();
    s.open_page(MAUD, EN);
    let state = "row-as-link";
    for n in 1..=5 {
        let row = at(state, &format!("li.row:nth-child({n})"));
        let main = format!("{row} > a.row-main");
        assert_eq!(s.count(&main), 1, "row {n} is a link as a whole");
        let (_, _, _, h) = rect(&s, &main);
        assert!(h >= 43.5, "row {n}: the link is {h} px high, under 44");
        let (_, _, _, row_h) = rect(&s, &row);
        assert!(row_h >= 43.5, "row {n} is {row_h} px high");
    }
    // A tap on the value, on the right edge and on the padding of the row follows the link.
    let first = at(state, "li.row:nth-child(1)");
    assert_eq!(
        hit(&s, &format!("{first} .row-value"), 0.5, 0.5, "a.row-main"),
        "a.row-main",
        "the value is over the link"
    );
    assert_eq!(hit(&s, &first, 0.97, 0.5, "a.row-main"), "a.row-main");
    assert_eq!(hit(&s, &first, 0.5, 0.05, "a.row-main"), "a.row-main");
    // The row's own button keeps its own target.
    let third = at(state, "li.row:nth-child(3)");
    assert_eq!(
        hit(
            &s,
            &format!("{third} .row-actions button"),
            0.5,
            0.5,
            "button"
        ),
        "button.btn"
    );
    // A click on the row goes where the link goes.
    s.click(&format!("{first} > a.row-main"));
    s.wait_until("location.pathname === '/maud/blocks-disclosure'", 3_000);
    s.assert_clean();
}

#[test]
fn the_keyboard_follows_the_link_and_the_focus_ring_goes_round_the_whole_row() {
    let mut s = Session::new();
    s.open_page(MAUD, EN);
    let main = at("row-as-link", "li.row:nth-child(2) > a.row-main");
    let row = at("row-as-link", "li.row:nth-child(2)");
    // Tab onto it (a key makes the focus ring show).
    s.focus(&at("row-as-link", "li.row:nth-child(1) > a.row-main"));
    s.press("Tab");
    let focused = s.focused();
    assert_eq!(focused.tag, "a");
    assert!(focused.class.contains("row-main"), "{focused:?}");
    assert!(focused.text.contains("Plank"), "{focused:?}");
    // The ring is drawn on the pseudo-element that covers the row, not round the text alone.
    assert_eq!(style_of(&s, &main, None, "outline-style"), "none");
    assert_eq!(
        style_of(&s, &main, Some("::after"), "outline-style"),
        "solid"
    );
    assert_eq!(style_of(&s, &main, Some("::after"), "outline-width"), "3px");
    let after_w: f64 = s.eval(&format!(
        "parseFloat(getComputedStyle(document.querySelector({}), '::after').width)",
        js_string(&main)
    ));
    let (_, _, row_w, _) = rect(&s, &row);
    assert!(
        (after_w - row_w).abs() <= 1.0,
        "the ring is {after_w} px wide, the row {row_w}"
    );
    s.screenshot("row-link-focus");
    // Enter follows it.
    s.press("Enter");
    s.wait_until("location.pathname === '/maud/blocks-disclosure'", 3_000);
    s.assert_clean();
}

#[test]
fn a_row_link_has_a_name_and_one_that_opens_a_new_tab_says_so_in_both_languages() {
    let mut s = Session::new();
    s.open_page(MAUD, EN);
    let first = s.ax_of(&at("row-as-link", "li.row:nth-child(1) > a.row-main"));
    assert_eq!(first.role, "link");
    assert!(
        first.name.contains("Bench press") && first.name.contains("The whole row is the link"),
        "{first:?}"
    );
    let ext = at("row-as-link", "li.row:nth-child(4) > a.row-main");
    assert_eq!(s.attr(&ext, "target").as_deref(), Some("_blank"));
    assert_eq!(s.attr(&ext, "rel").as_deref(), Some("noopener noreferrer"));
    let name = s.ax_of(&ext).name;
    assert!(name.contains("(opens in a new tab)"), "{name}");
    // Only a screen reader hears it.
    assert!(!s.text(&ext).contains("opens in a new tab") || s.exists(&format!("{ext} .sr-only")));
    // The same row in German.
    s.open_page(MAUD, View::phone().lang("de"));
    let name = s.ax_of(&ext).name;
    assert!(name.contains("(öffnet in einem neuen Tab)"), "{name}");
    // The rows that stay in the page have no target attribute.
    assert_eq!(
        s.attr(
            &at("row-as-link", "li.row:nth-child(1) > a.row-main"),
            "target"
        ),
        None
    );
}

#[test]
fn a_long_title_wraps_inside_a_row_with_a_picture_and_a_link() {
    let mut s = Session::new();
    for view in [
        View::small_phone().lang("en"),
        EN,
        View::desktop().lang("en"),
    ] {
        s.open_page(MAUD, view);
        let row = at("row-as-link", "li.row:nth-child(5)");
        let (rl, _, rw, _) = rect(&s, &row);
        let (tl, _, tw, _) = rect(&s, &format!("{row} .row-title"));
        assert!(
            tl >= rl - 0.5 && tl + tw <= rl + rw + 0.5,
            "the title ({tl}, {tw}) leaves the row ({rl}, {rw})"
        );
        s.assert_no_overflow();
    }
}

#[test]
fn a_row_that_is_a_button_runs_its_callback_by_mouse_and_keyboard() {
    let mut s = Session::new();
    s.check_page("/widgets/rows-more");
    s.open("/widgets/rows-more", EN);
    let state = "row-as-button";
    let main = at(state, "li.row:nth-child(1) > button.row-main");
    assert_eq!(s.count(&main), 1, "the row is a button as a whole");
    assert_eq!(s.attr(&main, "type").as_deref(), Some("button"));
    // The target is at least 44 px high and the value under it hits it.
    let (_, _, _, h) = rect(&s, &main);
    assert!(h >= 43.5, "the button is {h} px high");
    assert_eq!(
        hit(
            &s,
            &at(state, "li.row:nth-child(1) .row-value"),
            0.5,
            0.5,
            "button.row-main"
        ),
        "button.row-main"
    );
    // Not drawn like a browser's grey button: no border, no own background, the text at its start.
    assert_eq!(style_of(&s, &main, None, "border-top-width"), "0px");
    assert_eq!(style_of(&s, &main, None, "text-align"), "start");
    let ax = s.ax_of(&main);
    assert_eq!(ax.role, "button");
    assert!(ax.name.contains("Open the log"), "{ax:?}");
    let counted = at(state, "li.row:nth-child(1) .row-meta");
    assert_eq!(s.text(&counted), "Opened 0 times");
    s.click(&main);
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent === 'Opened 1 times'",
            js_string(&counted)
        ),
        2_000,
    );
    // Enter and Space both press a button; the ring is round the row.
    s.focus(&main);
    s.press("Shift+Tab");
    s.press("Tab");
    assert_eq!(s.focused().tag, "button");
    assert_eq!(
        style_of(&s, &main, Some("::after"), "outline-style"),
        "solid"
    );
    s.press("Enter");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent === 'Opened 2 times'",
            js_string(&counted)
        ),
        2_000,
    );
    s.press(" ");
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent === 'Opened 3 times'",
            js_string(&counted)
        ),
        2_000,
    );
    s.assert_clean();
}

#[test]
fn the_gallery_rows_that_are_links_keep_their_own_buttons() {
    let mut s = Session::new();
    s.open("/widgets/rows-more", EN);
    let state = "row-as-link";
    let third = at(state, "li.row:nth-child(3)");
    assert_eq!(
        hit(
            &s,
            &format!("{third} .row-actions button"),
            0.5,
            0.5,
            "button"
        ),
        "button.btn"
    );
    assert_eq!(hit(&s, &third, 0.5, 0.1, "a.row-main"), "a.row-main");
    let ext = at(state, "li.row:nth-child(4) > a.row-main");
    assert_eq!(s.attr(&ext, "target").as_deref(), Some("_blank"));
    assert!(s.ax_of(&ext).name.contains("(opens in a new tab)"));
    // The language switch changes the hint.
    s.open("/widgets/rows-more", View::phone().lang("de"));
    assert!(s.ax_of(&ext).name.contains("(öffnet in einem neuen Tab)"));
    // The picture rows come out clean and the picture beside the text.
    let picture = at("row-with-picture", "li.row:first-child");
    let (lead_l, _, lead_w, _) = rect(&s, &format!("{picture} .row-lead"));
    let (title_l, _, _, _) = rect(&s, &format!("{picture} .row-title"));
    assert!(lead_l + lead_w <= title_l + 0.5);
    s.assert_clean();
}

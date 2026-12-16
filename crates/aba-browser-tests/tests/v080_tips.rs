//! 0.8.0: the tooltip, the list of facts and the tone of a row, in headless Chrome under the
//! production CSP. The Leptos twin (`/widgets/tips`): the tip on hover (a mouse), on keyboard focus
//! and on a tap, Escape, a tap elsewhere, the place inside a 320 px viewport at both edges, the
//! control described by its tip. The maud twin (`/maud/blocks-tips`): the tip by CSS alone (hover,
//! focus). Both: contrast on every palette and scheme, a list of six facts on one line at 900 px
//! and wrapped at 320 px, the tint and the bar of a row.

use aba_browser_tests::{Session, View, js_string};
use aba_kit::theme::Palette;
use aba_kit::theme::contrast::{Rgb, ratio};
use aba_kit::theme::tokens::{self, Check};
use chromiumoxide::cdp::browser_protocol::input::{
    DispatchMouseEventParams, DispatchMouseEventType, GestureSourceType, SynthesizeTapGestureParams,
};

const GALLERY: &str = "/widgets/tips";
const MAUD: &str = "/maud/blocks-tips";
const EN: View = View::phone().lang("en");
const SMALL: View = View::small_phone().lang("en");

fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

/// The middle of the first element at `selector`, after it was scrolled to the middle of the window.
fn middle(s: &Session, selector: &str) -> (f64, f64) {
    let at: Vec<f64> = s.eval(&format!(
        "(() => {{ const t = document.querySelector({}); t.scrollIntoView({{ block: 'center' }}); \
         const r = t.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; }})()",
        js_string(selector)
    ));
    (at[0], at[1])
}

/// Moves the mouse to the middle of `selector` (a hover).
fn hover(s: &Session, selector: &str) {
    let (x, y) = middle(s, selector);
    move_mouse(s, x, y);
}

fn move_mouse(s: &Session, x: f64, y: f64) {
    let event = DispatchMouseEventParams::builder()
        .r#type(DispatchMouseEventType::MouseMoved)
        .x(x)
        .y(y)
        .build()
        .expect("a mouse event");
    s.block_on(s.page().execute(event)).expect("a mouse move");
}

/// A finger's tap on the middle of `selector` (a synthesized touch gesture: pointer events of type
/// touch, then the click).
fn tap(s: &Session, selector: &str) {
    let (x, y) = middle(s, selector);
    let gesture = SynthesizeTapGestureParams::builder()
        .x(x)
        .y(y)
        .gesture_source_type(GestureSourceType::Touch)
        .build()
        .expect("a tap");
    s.block_on(s.page().execute(gesture)).expect("a tap");
}

/// The JavaScript condition "the tip inside `anchor` is shown and in its place".
fn shown_js(anchor: &str) -> String {
    format!(
        "(() => {{ const t = document.querySelector({}); if (!t) return false; \
         const c = getComputedStyle(t); return c.display !== 'none' && c.visibility === 'visible'; }})()",
        js_string(&format!("{anchor} > .tip"))
    )
}

fn is_shown(s: &Session, anchor: &str) -> bool {
    s.eval(&shown_js(anchor))
}

fn wait_shown(s: &Session, anchor: &str) {
    s.wait_until(&shown_js(anchor), 3_000);
}

fn wait_hidden(s: &Session, anchor: &str) {
    s.wait_until(&format!("!({})", shown_js(anchor)), 3_000);
}

/// The tip's box: (left, top, right, bottom) in the viewport.
fn tip_box(s: &Session, anchor: &str) -> (f64, f64, f64, f64) {
    let r: Vec<f64> = s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); \
         return [r.left, r.top, r.right, r.bottom]; }})()",
        js_string(&format!("{anchor} > .tip"))
    ));
    (r[0], r[1], r[2], r[3])
}

fn viewport_width(s: &Session) -> f64 {
    s.eval("document.documentElement.clientWidth")
}

fn style_of(s: &Session, selector: &str, property: &str) -> String {
    s.eval(&format!(
        "getComputedStyle(document.querySelector({})).getPropertyValue({})",
        js_string(selector),
        js_string(property)
    ))
}

fn colour(s: &Session, selector: &str, property: &str) -> Rgb {
    let css = style_of(s, selector, property);
    Rgb::parse_css_rgb(&css).unwrap_or_else(|| panic!("{selector} {property}: {css}"))
}

/// Panics unless `fg` on `bg` reaches the ratio the palette asks of body text.
fn assert_text_contrast(palette: Palette, fg: Rgb, bg: Rgb, what: &str) {
    let check = Check {
        fg: "-",
        bg: "-",
        min: 4.5,
        why: "text",
    };
    let need = tokens::required(&check, palette);
    let got = ratio(fg, bg);
    assert!(
        got >= need,
        "{what}: {got:.2} < {need} in {}",
        palette.name()
    );
}

// ---- both twins: the pages are clean, nothing overflows --------------------------------------

#[test]
fn the_gallery_page_is_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page(GALLERY);
}

#[test]
fn the_maud_page_is_clean_in_every_view() {
    let mut s = Session::new();
    for view in View::all() {
        s.open_page(MAUD, view);
        s.assert_clean();
        s.assert_no_overflow();
        s.screenshot(&format!("tips-maud-{}", view.slug()));
    }
}

// ---- the Leptos twin: hover, focus, tap, Escape ----------------------------------------------

#[test]
fn a_tip_shows_on_hover_and_goes_when_the_pointer_leaves() {
    let mut s = Session::new();
    s.open(GALLERY, EN);
    let anchor = at("tip-text", ".tip-anchor");
    assert!(!is_shown(&s, &anchor), "hidden before the hover");
    assert_eq!(
        s.attr(&at("tip-text", ".tip"), "role").as_deref(),
        Some("tooltip")
    );
    assert!(
        s.exists(&at("tip-text", ".tip[hidden]")),
        "hidden for a screen reader too"
    );
    hover(&s, &at("tip-text", "#tip-text-trigger"));
    wait_shown(&s, &anchor);
    assert!(!s.exists(&at("tip-text", ".tip[hidden]")));
    assert!(s.text(&at("tip-text", ".tip")).contains("20 minutes"));
    // The pointer may move onto the tip: it stays (WCAG 1.4.13).
    let (l, t, r, b) = tip_box(&s, &anchor);
    move_mouse(&s, (l + r) / 2.0, (t + b) / 2.0);
    s.sleep_ms(400);
    assert!(
        is_shown(&s, &anchor),
        "the tip stays while the pointer is on it"
    );
    // And away: it goes.
    move_mouse(&s, 5.0, 5.0);
    wait_hidden(&s, &anchor);
    s.assert_clean();
}

#[test]
fn a_tip_shows_at_once_on_keyboard_focus_and_escape_hides_it() {
    let mut s = Session::new();
    s.open(GALLERY, EN);
    let first = at("tip-text", ".tip-anchor");
    // The anchor of a text trigger is a tab stop, described by its tip.
    assert_eq!(s.attr(&first, "tabindex").as_deref(), Some("0"));
    let id = s.attr(&at("tip-text", ".tip"), "id").expect("a tip id");
    assert_eq!(
        s.attr(&first, "aria-describedby").as_deref(),
        Some(id.as_str())
    );
    s.focus(&first);
    s.press("Shift+Tab");
    s.press("Tab");
    assert_eq!(s.focused().tag, "span");
    wait_shown(&s, &first);
    s.press("Escape");
    wait_hidden(&s, &first);
    assert_eq!(s.focused().tag, "span", "the focus stays");
    // Tab on to the control: its tip shows, and the button is described by it.
    s.press("Tab");
    let control = at("tip-control", ".tip-anchor");
    assert_eq!(s.focused().tag, "button");
    wait_shown(&s, &control);
    let tip_id = s.attr(&at("tip-control", ".tip"), "id").expect("a tip id");
    assert_eq!(
        s.attr(&at("tip-control", "button"), "aria-describedby")
            .as_deref(),
        Some(tip_id.as_str())
    );
    // The tip goes with the focus.
    s.press("Tab");
    wait_hidden(&s, &control);
    s.assert_clean();
}

#[test]
fn a_tap_opens_the_tip_of_text_and_a_tap_elsewhere_or_escape_closes_it() {
    let mut s = Session::new();
    s.open(GALLERY, EN);
    let anchor = at("tip-text", ".tip-anchor");
    tap(&s, &at("tip-text", "#tip-text-trigger"));
    wait_shown(&s, &anchor);
    // A tap on the heading of another state closes it.
    tap(&s, &at("tip-below", "h2"));
    wait_hidden(&s, &anchor);
    // Again, then Escape.
    tap(&s, &at("tip-text", "#tip-text-trigger"));
    wait_shown(&s, &anchor);
    s.press("Escape");
    wait_hidden(&s, &anchor);
    // A tap on the trigger again toggles.
    tap(&s, &at("tip-text", "#tip-text-trigger"));
    wait_shown(&s, &anchor);
    tap(&s, &at("tip-text", "#tip-text-trigger"));
    wait_hidden(&s, &anchor);
    s.assert_clean();
}

#[test]
fn a_tip_below_stands_under_its_trigger_and_one_above_over_it() {
    let mut s = Session::new();
    s.open(GALLERY, View::desktop().lang("en"));
    let below = at("tip-below", ".tip-anchor");
    hover(&s, &at("tip-below", "#tip-below-trigger"));
    wait_shown(&s, &below);
    let (_, top, _, _) = tip_box(&s, &below);
    let trigger: f64 = s.eval(&format!(
        "document.querySelector({}).getBoundingClientRect().bottom",
        js_string(&at("tip-below", "#tip-below-trigger"))
    ));
    assert!(
        top >= trigger,
        "the tip starts at {top}, under the trigger's {trigger}"
    );
    move_mouse(&s, 5.0, 5.0);
    let above = at("tip-text", ".tip-anchor");
    hover(&s, &at("tip-text", "#tip-text-trigger"));
    wait_shown(&s, &above);
    let (_, _, _, bottom) = tip_box(&s, &above);
    let trigger: f64 = s.eval(&format!(
        "document.querySelector({}).getBoundingClientRect().top",
        js_string(&at("tip-text", "#tip-text-trigger"))
    ));
    assert!(
        bottom <= trigger,
        "the tip ends at {bottom}, over the trigger's {trigger}"
    );
    s.assert_clean();
}

#[test]
fn a_tip_stays_inside_a_320_px_viewport_at_both_edges() {
    for view in [SMALL, EN, View::desktop().lang("en")] {
        let mut s = Session::new();
        s.open(GALLERY, view);
        for (state, trigger) in [
            ("tip-edges", "#tip-start-trigger"),
            ("tip-edges", "#tip-end-trigger"),
            ("tip-facts", "#tip-facts-trigger"),
        ] {
            let anchor = at(state, &format!(".tip-anchor:has({trigger})"));
            hover(&s, &at(state, trigger));
            wait_shown(&s, &anchor);
            let width = viewport_width(&s);
            let (l, _, r, _) = tip_box(&s, &anchor);
            assert!(
                l >= 7.5 && r <= width - 7.5,
                "{} {trigger}: the tip spans {l:.1} to {r:.1} in {width} px",
                view.slug()
            );
            s.assert_no_overflow();
            s.screenshot(&format!("tip-edge-{}-{}", view.slug(), &trigger[5..]));
            move_mouse(&s, 5.0, 5.0);
            wait_hidden(&s, &anchor);
        }
        s.assert_clean();
    }
}

#[test]
fn a_tip_that_has_no_room_above_flips_below() {
    let mut s = Session::new();
    s.open(GALLERY, View::desktop().lang("en"));
    // The first state's trigger at the very top of the scrolled page: no room above it.
    let anchor = at("tip-text", ".tip-anchor");
    s.eval_json("window.scrollTo(0, 0); null");
    let top: f64 = s.eval(&format!(
        "document.querySelector({}).getBoundingClientRect().top",
        js_string(&at("tip-text", "#tip-text-trigger"))
    ));
    // Scroll the page so that the trigger sits 30 px under the window's top.
    s.eval_json(&format!("window.scrollBy(0, {}); null", top - 30.0));
    let (x, y) = {
        let at: Vec<f64> = s.eval(&format!(
            "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); \
             return [r.left + r.width / 2, r.top + r.height / 2]; }})()",
            js_string(&at("tip-text", "#tip-text-trigger"))
        ));
        (at[0], at[1])
    };
    move_mouse(&s, x, y);
    wait_shown(&s, &anchor);
    assert!(
        s.exists(&at("tip-text", ".tip-anchor.tip-below")),
        "the anchor says it flipped"
    );
    let (_, top, _, _) = tip_box(&s, &anchor);
    assert!(top >= 8.0, "the flipped tip starts at {top}");
    s.assert_clean();
}

// ---- the maud twin: CSS only ------------------------------------------------------------------

#[test]
fn the_maud_tip_shows_on_hover_and_on_focus_with_css_alone() {
    let mut s = Session::new();
    s.open_page(MAUD, View::desktop().lang("en"));
    let anchor = at("tip-text", ".tip-anchor");
    assert_eq!(s.attr(&anchor, "tabindex").as_deref(), Some("0"));
    let id = s.attr(&at("tip-text", ".tip"), "id").expect("a tip id");
    assert_eq!(
        s.attr(&anchor, "aria-describedby").as_deref(),
        Some(id.as_str())
    );
    assert!(!is_shown(&s, &anchor));
    hover(&s, &at("tip-text", "#tip-text-trigger"));
    wait_shown(&s, &anchor);
    s.screenshot("tip-maud-hover");
    move_mouse(&s, 5.0, 5.0);
    wait_hidden(&s, &anchor);
    // The keyboard: Tab onto the anchor.
    s.focus(&anchor);
    s.press("Shift+Tab");
    s.press("Tab");
    wait_shown(&s, &anchor);
    // The control's tip stands by the id the page gave it.
    let control = at("tip-control", ".tip-anchor");
    s.press("Tab");
    wait_shown(&s, &control);
    assert_eq!(
        s.attr(&at("tip-control", ".tip"), "id").as_deref(),
        Some("tip-control-tip")
    );
    // A tip below, a tip with facts in it.
    assert!(s.exists(&at("tip-below", ".tip-anchor.tip-below")));
    hover(&s, &at("tip-facts", "#tip-facts-trigger"));
    wait_shown(&s, &at("tip-facts", ".tip-anchor"));
    assert_eq!(s.count(&at("tip-facts", ".tip .fact-item")), 6);
    s.assert_clean();
}

// ---- the list of facts ------------------------------------------------------------------------

/// The `top` and `right` of every item of the state's list.
fn fact_boxes(s: &Session, state: &str) -> Vec<(f64, f64)> {
    let boxes: Vec<Vec<f64>> = s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => {{ const r = e.getBoundingClientRect(); return [r.top, r.right]; }})",
        js_string(&at(state, ".fact-list > .fact-item"))
    ));
    boxes.into_iter().map(|b| (b[0], b[1])).collect()
}

#[test]
fn six_facts_stay_on_one_line_at_900_px_and_wrap_at_320_px_without_overflow() {
    for (gallery, page, state) in [(true, GALLERY, "fact-list"), (false, MAUD, "fact-list")] {
        let mut s = Session::new();
        let wide = View::new(900).lang("en");
        if gallery {
            s.open(page, wide);
        } else {
            s.open_page(page, wide);
        }
        let items = fact_boxes(&s, state);
        assert_eq!(items.len(), 6);
        assert!(
            items.iter().all(|(top, _)| (top - items[0].0).abs() < 1.0),
            "{page}: one line at 900 px: {items:?}"
        );
        s.assert_no_overflow();
        if gallery {
            s.open(page, SMALL);
        } else {
            s.open_page(page, SMALL);
        }
        let items = fact_boxes(&s, state);
        assert!(
            items.iter().any(|(top, _)| (top - items[0].0).abs() > 4.0),
            "{page}: wraps at 320 px: {items:?}"
        );
        let width = viewport_width(&s);
        assert!(
            items.iter().all(|(_, right)| *right <= width),
            "{page}: inside {width} px"
        );
        s.assert_no_overflow();
        s.screenshot(&format!(
            "facts-{}",
            if gallery { "gallery" } else { "maud" }
        ));
        s.assert_clean();
    }
}

#[test]
fn a_fact_says_its_label_to_a_screen_reader_and_in_its_tooltip() {
    let mut s = Session::new();
    s.open(GALLERY, EN);
    let item = at("fact-list", ".fact-item:first-child");
    assert_eq!(s.attr(&item, "title").as_deref(), Some("Time"));
    // Read in order, the label comes first (it is `sr-only`, still in the text).
    assert_eq!(s.text(&item), "Time: 25 min");
    // No label: no title and no spoken lead.
    let plain = at("fact-list", ".fact-item:nth-child(4)");
    assert!(s.attr(&plain, "title").is_none());
    assert_eq!(s.count(&format!("{plain} .sr-only")), 0);
}

// ---- contrast on every palette ----------------------------------------------------------------

#[test]
fn the_tip_the_facts_and_the_tinted_rows_read_at_their_ratio_in_every_palette() {
    let mut s = Session::new();
    for palette in Palette::ALL {
        for dark in [false, true] {
            for (gallery, page) in [(true, GALLERY), (false, MAUD)] {
                let view = View::new(390).palette(palette.name()).lang("en");
                let view = if dark { view.dark() } else { view.light() };
                if gallery {
                    s.open(page, view);
                } else {
                    s.open_page(page, view);
                }
                let what = |x: &str| format!("{} {} {x}", view.slug(), page);
                // The tip: its text on its own background.
                let tip = at("tip-text", ".tip");
                assert_text_contrast(
                    palette,
                    colour(&s, &tip, "color"),
                    colour(&s, &tip, "background-color"),
                    &what("tip text"),
                );
                // Facts in a tip or on the page, in each tone, on the card's surface (the tip).
                let surface = colour(&s, &tip, "background-color");
                for tone in ["", ".tone-ok", ".tone-warn", ".tone-danger", ".tone-info"] {
                    let item = at("fact-list", &format!(".fact-item{tone} .fact-text"));
                    assert_text_contrast(
                        palette,
                        colour(&s, &item, "color"),
                        surface,
                        &what(&format!("fact {tone}")),
                    );
                    let page_bg = colour(&s, "body", "background-color");
                    assert_text_contrast(
                        palette,
                        colour(&s, &item, "color"),
                        page_bg,
                        &what(&format!("fact {tone} on the page")),
                    );
                }
                // A tinted row: the title and the value on the tint, the second line too.
                for tone in ["ok", "warn", "danger", "info"] {
                    let row = at("row-tone", &format!(".row.tone-{tone}"));
                    let tint = colour(&s, &row, "background-color");
                    for part in [".row-title", ".row-value", ".row-meta"] {
                        assert_text_contrast(
                            palette,
                            colour(&s, &format!("{row} {part}"), "color"),
                            tint,
                            &what(&format!("row {tone} {part}")),
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_tinted_row_has_a_tint_and_a_bar_on_its_start_side() {
    let mut s = Session::new();
    s.open_page(MAUD, EN);
    let bar = |tone: &str| {
        let row = at("row-tone", &format!(".row.tone-{tone}"));
        (
            style_of(&s, &row, "border-inline-start-width"),
            colour(&s, &row, "border-inline-start-color"),
            colour(&s, &row, "background-color"),
        )
    };
    let plain: String = style_of(
        &s,
        &at("row-tone", ".row:last-child"),
        "border-inline-start-width",
    );
    assert_eq!(plain, "0px", "the plain row has no bar");
    let seen: Vec<_> = ["ok", "warn", "danger", "info"].map(bar).to_vec();
    for (width, bar_colour, tint) in &seen {
        assert_eq!(width, "3px");
        assert_ne!(bar_colour, tint, "the bar differs from the tint");
    }
    // Four tones, four different tints.
    for i in 0..seen.len() {
        for j in i + 1..seen.len() {
            assert_ne!(seen[i].2, seen[j].2, "tones {i} and {j} share a tint");
        }
    }
    s.screenshot("row-tone-maud");
    s.assert_clean();
    s.assert_no_overflow();
}

#[test]
fn a_tinted_row_in_the_gallery_keeps_its_badge_and_its_text() {
    let mut s = Session::new();
    s.open(GALLERY, EN);
    let row = at("row-tone", ".row.tone-ok");
    assert_eq!(
        s.count(&format!("{row} .badge")),
        1,
        "the tint is not the only sign"
    );
    s.screenshot("row-tone-gallery");
    s.assert_clean();
    s.assert_no_overflow();
}

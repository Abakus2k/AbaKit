//! 0.9.0: the action menu, in headless Chrome under the production CSP. The Leptos twin
//! (`/widgets/menu`) is the WAI-ARIA menu button: the trigger's `aria-haspopup` and
//! `aria-expanded`, the list's role and name, the focus on the first item when it opens, the arrow
//! keys (a disabled item skipped, wrapping), Home and End, Escape, a press outside, Tab, a choice
//! (the focus goes back to the trigger before the app's callback runs), a tap, the place inside a
//! 320 px viewport at both edges, the flip above the trigger, a menu the app holds, a trigger of
//! the app's own, and a menu inside a sheet (Escape closes only the menu). The maud twin
//! (`/maud/menu`) is a native `details`: it opens by the summary, holds links and one-button forms
//! (a post reaches the server), a disabled entry is no stop, and nothing promises keys it has not.
//! Both: contrast on every palette and scheme, every page clean in every view.

use aba_browser_tests::{Session, View, js_string};
use aba_kit::theme::Palette;
use aba_kit::theme::contrast::{Rgb, ratio};
use aba_kit::theme::tokens::{self, Check};

const GALLERY: &str = "/widgets/menu";
const MAUD: &str = "/maud/menu";
const EN: View = View::phone().lang("en");
const SMALL: View = View::small_phone().lang("en");

fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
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

/// The box of the first element at `selector`: (left, top, right, bottom) in the viewport.
fn bounds(s: &Session, selector: &str) -> (f64, f64, f64, f64) {
    let r: Vec<f64> = s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); \
         return [r.left, r.top, r.right, r.bottom]; }})()",
        js_string(selector)
    ));
    (r[0], r[1], r[2], r[3])
}

/// Whether the element at `selector` is rendered (a closed `details` skips the rendering of its list).
fn shown(s: &Session, selector: &str) -> bool {
    s.eval(&format!(
        "document.querySelector({}).checkVisibility()",
        js_string(selector)
    ))
}

fn viewport_width(s: &Session) -> f64 {
    s.eval("document.documentElement.clientWidth")
}

fn expanded(s: &Session, trigger: &str) -> bool {
    s.attr(trigger, "aria-expanded").as_deref() == Some("true")
}

/// Waits until the trigger says it is open (or closed).
fn wait_expanded(s: &Session, trigger: &str, want: bool) {
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('aria-expanded') === '{want}'",
            js_string(trigger)
        ),
        3000,
    );
}

/// The text of the item that has the focus (empty when it is no menu item).
fn focused_item(s: &Session) -> String {
    let f = s.focused();
    if f.role == "menuitem" {
        f.text
    } else {
        format!("[{} {}]", f.tag, f.id)
    }
}

fn wait_focus_on_item(s: &Session, text: &str) {
    s.wait_until(
        &format!(
            "(() => {{ const e = document.activeElement; return !!e && e.getAttribute('role') === 'menuitem' && e.textContent.trim() === {}; }})()",
            js_string(text)
        ),
        3000,
    );
}

fn chosen(s: &Session) -> String {
    s.attr("[data-chosen]", "data-chosen").unwrap_or_default()
}

/// The first demo menu: the trigger and the list of the state `menu-end`.
const END: &str = "menu-end";

fn trigger(state: &str) -> String {
    at(state, ".menu-trigger")
}

fn list(state: &str) -> String {
    at(state, ".menu-list")
}

fn open_menu(s: &mut Session, view: View) {
    s.open(GALLERY, view);
    s.click(&trigger(END));
    wait_expanded(s, &trigger(END), true);
    wait_focus_on_item(s, "Edit");
}

// ---- both twins: the pages are clean, nothing overflows ----------------------------------------

#[test]
fn the_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page(GALLERY);
    for view in View::all() {
        s.open_page(MAUD, view);
        s.assert_clean();
        s.assert_no_overflow();
        s.screenshot(&format!("maud-menu-{}", view.slug()));
    }
}

#[test]
fn an_open_menu_does_not_overflow_the_page_at_320_px() {
    let mut s = Session::new();
    for state in ["menu-end", "menu-start"] {
        s.open(GALLERY, SMALL);
        s.click(&trigger(state));
        wait_expanded(&s, &trigger(state), true);
        s.assert_no_overflow();
        s.screenshot(&format!("menu-open-{state}-320"));
    }
}

// ---- the Leptos twin ---------------------------------------------------------------------------

#[test]
fn a_closed_menu_is_a_named_trigger_and_nothing_else_in_the_accessibility_tree() {
    let mut s = Session::new();
    s.open(GALLERY, EN);
    let node = s.ax_of(&trigger(END));
    assert_eq!(
        (node.role.as_str(), node.name.as_str()),
        ("button", "More actions for Tomato soup")
    );
    assert_eq!(node.prop("hasPopup"), "menu");
    assert_eq!(node.prop("expanded"), "false");
    assert_eq!(
        s.attr(&trigger(END), "title").as_deref(),
        Some("More actions for Tomato soup")
    );
    assert_eq!(style_of(&s, &list(END), "display"), "none");
    // Hidden: no menu and no item for a screen reader.
    assert!(
        s.ax_tree()
            .iter()
            .all(|n| n.role != "menu" && n.role != "menuitem"),
        "{:?}",
        s.ax_tree()
    );
    let (w, h) = {
        let b = bounds(&s, &trigger(END));
        (b.2 - b.0, b.3 - b.1)
    };
    assert!(w >= 44.0 && h >= 44.0, "{w} x {h}");
    s.assert_clean();
}

#[test]
fn a_click_opens_the_menu_with_the_focus_on_its_first_item() {
    let mut s = Session::new();
    open_menu(&mut s, EN);
    let menu = list(END);
    assert_ne!(style_of(&s, &menu, "display"), "none");
    let node = s.ax_of(&menu);
    assert_eq!(node.role, "menu");
    assert_eq!(
        node.name, "More actions for Tomato soup",
        "named by the trigger"
    );
    assert_eq!(s.ax_of(&trigger(END)).prop("expanded"), "true");
    // Four items, named by their text; the disabled one is announced as disabled.
    let items = at(END, ".menu-item");
    assert_eq!(s.count(&items), 4);
    for (index, name) in ["Edit", "Export", "Archive", "Delete"].iter().enumerate() {
        let item = format!("{menu} .menu-item:nth-child({})", index + 1);
        let node = s.ax_of(&item);
        assert_eq!(
            (node.role.as_str(), node.name.as_str()),
            ("menuitem", *name)
        );
    }
    assert_eq!(
        s.ax_of(&format!("{menu} .menu-item:nth-child(3)"))
            .prop("disabled"),
        "true"
    );
    // The list stands under the trigger, 44 px per item, and its edge ends where the trigger's does.
    let t = bounds(&s, &trigger(END));
    let l = bounds(&s, &menu);
    assert!(l.1 >= t.3, "below the trigger: {l:?} {t:?}");
    for index in 1..=4 {
        let b = bounds(&s, &format!("{menu} .menu-item:nth-child({index})"));
        assert!(b.3 - b.1 >= 44.0, "item {index}: {b:?}");
    }
    // The danger item has its own colour and an icon (never colour alone: its word says it).
    let danger = format!("{menu} .menu-item.danger");
    assert_ne!(
        style_of(&s, &danger, "color"),
        style_of(&s, &format!("{menu} .menu-item:nth-child(1)"), "color")
    );
    assert_eq!(s.count(&format!("{danger} svg")), 1);
    s.screenshot("menu-open");
    s.assert_clean();
}

#[test]
fn the_arrows_move_skip_the_disabled_item_wrap_and_home_and_end_go_to_the_ends() {
    let mut s = Session::new();
    open_menu(&mut s, EN);
    s.press("ArrowDown");
    assert_eq!(focused_item(&s), "Export");
    s.press("ArrowDown");
    assert_eq!(
        focused_item(&s),
        "Delete",
        "Archive is disabled and skipped"
    );
    s.press("ArrowDown");
    assert_eq!(focused_item(&s), "Edit", "wraps to the first");
    s.press("ArrowUp");
    assert_eq!(focused_item(&s), "Delete", "wraps to the last");
    s.press("ArrowUp");
    assert_eq!(
        focused_item(&s),
        "Export",
        "Archive is skipped going up too"
    );
    s.press("Home");
    assert_eq!(focused_item(&s), "Edit");
    s.press("End");
    assert_eq!(focused_item(&s), "Delete");
    // Only one item is a Tab stop at all: none (the arrows move, Tab leaves).
    assert_eq!(
        s.eval::<usize>(&format!(
            "[...document.querySelectorAll({})].filter(e => e.tabIndex >= 0).length",
            js_string(&at(END, ".menu-item"))
        )),
        0
    );
    s.assert_clean();
}

#[test]
fn escape_closes_the_menu_and_the_focus_goes_back_to_the_trigger() {
    let mut s = Session::new();
    open_menu(&mut s, EN);
    s.press("ArrowDown");
    s.press("Escape");
    wait_expanded(&s, &trigger(END), false);
    assert_eq!(style_of(&s, &list(END), "display"), "none");
    assert_eq!(s.focused().id, s.attr(&trigger(END), "id").unwrap());
    assert_eq!(chosen(&s), "", "nothing was chosen");
    s.assert_clean();
}

#[test]
fn a_press_outside_closes_the_menu_and_leaves_the_focus_where_it_was_pressed() {
    let mut s = Session::new();
    open_menu(&mut s, EN);
    // On something that takes the focus: a button of another state.
    s.click("[data-open='menu-sheet']");
    wait_expanded(&s, &trigger(END), false);
    assert_eq!(s.focused().tag, "button");
    assert_ne!(s.focused().id, s.attr(&trigger(END), "id").unwrap());
    // On plain text: closes too.
    open_menu(&mut s, EN);
    s.click(&at("chosen", "p"));
    wait_expanded(&s, &trigger(END), false);
    assert_eq!(chosen(&s), "");
}

#[test]
fn a_tap_opens_and_a_tap_outside_closes_it() {
    let mut s = Session::new();
    s.open(GALLERY, EN);
    s.touch_click(&trigger(END));
    wait_expanded(&s, &trigger(END), true);
    wait_focus_on_item(&s, "Edit");
    s.touch_click(&at("chosen", "p"));
    wait_expanded(&s, &trigger(END), false);
    // A tap on the trigger toggles it.
    s.touch_click(&trigger(END));
    wait_expanded(&s, &trigger(END), true);
    s.touch_click(&trigger(END));
    wait_expanded(&s, &trigger(END), false);
    s.assert_clean();
}

#[test]
fn a_choice_closes_the_menu_returns_the_focus_to_the_trigger_and_runs_the_action() {
    let mut s = Session::new();
    open_menu(&mut s, EN);
    s.click(&at(END, ".menu-item.danger"));
    wait_expanded(&s, &trigger(END), false);
    s.wait_until(
        "document.querySelector('[data-chosen]').dataset.chosen === 'delete'",
        3000,
    );
    assert_eq!(s.focused().id, s.attr(&trigger(END), "id").unwrap());
    // With the keyboard: Enter on the focused item.
    s.press("Enter");
    wait_expanded(&s, &trigger(END), true);
    wait_focus_on_item(&s, "Edit");
    s.press("ArrowDown");
    s.press("Enter");
    wait_expanded(&s, &trigger(END), false);
    s.wait_until(
        "document.querySelector('[data-chosen]').dataset.chosen === 'export'",
        3000,
    );
    assert_eq!(s.focused().id, s.attr(&trigger(END), "id").unwrap());
    // Space chooses too.
    s.press(" ");
    wait_focus_on_item(&s, "Edit");
    s.press(" ");
    s.wait_until(
        "document.querySelector('[data-chosen]').dataset.chosen === 'edit'",
        3000,
    );
    s.assert_clean();
}

#[test]
fn a_disabled_item_takes_no_click() {
    let mut s = Session::new();
    open_menu(&mut s, EN);
    let archive = at(END, ".menu-item:nth-child(3)");
    assert_eq!(style_of(&s, &archive, "cursor"), "not-allowed");
    s.eval_json(&format!(
        "document.querySelector({}).click()",
        js_string(&archive)
    ));
    s.sleep_ms(150);
    assert!(expanded(&s, &trigger(END)), "still open");
    assert_eq!(chosen(&s), "");
}

#[test]
fn arrow_keys_on_the_trigger_open_the_menu_at_either_end() {
    let mut s = Session::new();
    s.open(GALLERY, EN);
    s.focus(&trigger(END));
    s.press("ArrowDown");
    wait_expanded(&s, &trigger(END), true);
    wait_focus_on_item(&s, "Edit");
    s.press("Escape");
    wait_expanded(&s, &trigger(END), false);
    s.press("ArrowUp");
    wait_expanded(&s, &trigger(END), true);
    wait_focus_on_item(&s, "Delete");
    // Enter and Space on the trigger are the click: they open it too.
    s.press("Escape");
    wait_expanded(&s, &trigger(END), false);
    s.press("Enter");
    wait_expanded(&s, &trigger(END), true);
    wait_focus_on_item(&s, "Edit");
    s.assert_clean();
}

#[test]
fn tab_closes_the_menu_and_moves_on_from_the_trigger() {
    let mut s = Session::new();
    open_menu(&mut s, EN);
    s.press("Tab");
    wait_expanded(&s, &trigger(END), false);
    let focused = s.focused();
    assert_ne!(focused.role, "menuitem", "{focused:?}");
    assert_ne!(
        focused.id,
        s.attr(&trigger(END), "id").unwrap(),
        "moved on: {focused:?}"
    );
    s.assert_clean();
}

#[test]
fn the_menu_stays_inside_a_320_px_viewport_at_both_edges() {
    let mut s = Session::new();
    for state in ["menu-end", "menu-start"] {
        s.open(GALLERY, SMALL);
        s.click(&trigger(state));
        wait_expanded(&s, &trigger(state), true);
        s.sleep_ms(150);
        let b = bounds(&s, &list(state));
        let w = viewport_width(&s);
        assert!(b.0 >= 7.9 && b.2 <= w - 7.9, "{state}: {b:?} in {w}");
    }
}

#[test]
fn the_menu_opens_above_the_trigger_when_there_is_no_room_below() {
    let mut s = Session::new();
    s.open(GALLERY, EN);
    let last = trigger("menu-last");
    // The trigger at the very bottom of the window: no room below.
    s.eval_json(&format!(
        "document.querySelector({}).scrollIntoView({{ block: 'end' }})",
        js_string(&last)
    ));
    s.eval_json("window.scrollTo(0, document.documentElement.scrollHeight)");
    s.eval_json(&format!(
        "(() => {{ const t = document.querySelector({}); const r = t.getBoundingClientRect(); \
         window.scrollBy(0, r.bottom - (window.innerHeight - 4)); }})()",
        js_string(&last)
    ));
    s.click(&last);
    wait_expanded(&s, &last, true);
    s.sleep_ms(150);
    let l = bounds(&s, &list("menu-last"));
    let t = bounds(&s, &last);
    assert!(
        l.3 <= t.1 + 0.5,
        "above the trigger: list {l:?}, trigger {t:?}"
    );
    assert!(s.eval::<bool>(&format!(
        "document.querySelector({}).classList.contains('above')",
        js_string(&list("menu-last"))
    )));
    s.screenshot("menu-above");
    s.assert_clean();
}

#[test]
fn a_menu_the_app_holds_follows_its_state_and_opens_above_when_asked() {
    let mut s = Session::new();
    s.open(GALLERY, EN);
    let held = trigger("menu-held");
    let flag = at("menu-held", "[data-held]");
    assert_eq!(s.attr(&flag, "data-held").as_deref(), Some("false"));
    s.click(&held);
    wait_expanded(&s, &held, true);
    assert_eq!(s.attr(&flag, "data-held").as_deref(), Some("true"));
    s.sleep_ms(150);
    let l = bounds(&s, &list("menu-held"));
    let t = bounds(&s, &held);
    assert!(
        l.3 <= t.1 + 0.5,
        "asked to open above: list {l:?}, trigger {t:?}"
    );
    // The app closes it from outside.
    s.click(&at("menu-held", ".btn-row > button:last-of-type"));
    wait_expanded(&s, &held, false);
    assert_eq!(s.attr(&flag, "data-held").as_deref(), Some("false"));
    // Escape writes the person's closing back into the app's state too.
    s.click(&held);
    wait_expanded(&s, &held, true);
    s.press("Escape");
    wait_expanded(&s, &held, false);
    assert_eq!(s.attr(&flag, "data-held").as_deref(), Some("false"));
}

/// What covers an item of the first row's open list in `state`: one entry per item whose point at
/// the list's end edge (where the next rows' triggers sit, so the place that went wrong) is not the
/// item itself (the tag of what is there instead), joined; empty when every item is topmost there.
fn covered_items(s: &Session, state: &str) -> String {
    s.eval(&format!(
        "[...document.querySelectorAll({})].map(item => {{ \
         const r = item.getBoundingClientRect(); \
         const e = document.elementFromPoint(r.right - 22, r.top + r.height / 2); \
         return e && e.closest('.menu-item') === item ? '' : (e ? e.tagName + '.' + e.className : 'none'); \
         }}).filter(x => x !== '').join(' | ')",
        js_string(&at(state, "li:first-child .menu-list .menu-item"))
    ))
}

#[test]
fn an_open_menu_in_a_linked_row_is_above_the_rows_after_it() {
    let mut s = Session::new();
    // Leptos: the list of row 1 drops over rows 2 and 3, and its last item takes the click.
    s.open(GALLERY, EN);
    let first = at("menu-in-rows", "li:first-child .menu-trigger");
    s.click(&first);
    wait_expanded(&s, &first, true);
    s.sleep_ms(150);
    assert_eq!(covered_items(&s, "menu-in-rows"), "");
    s.click(&at(
        "menu-in-rows",
        "li:first-child .menu-list .menu-item:last-child",
    ));
    wait_expanded(&s, &first, false);
    s.wait_until(
        "document.querySelector('[data-chosen]').dataset.chosen === 'delete'",
        3000,
    );
    // maud: the same list under the same rule.
    s.open_page(MAUD, EN);
    let summary = at("menu-in-rows", "li:first-child summary");
    s.click(&summary);
    s.wait_until(
        &format!(
            "document.querySelector({}).closest('details').open",
            js_string(&summary)
        ),
        3000,
    );
    assert_eq!(covered_items(&s, "menu-in-rows"), "");
}

#[test]
fn a_trigger_of_the_apps_own_works_with_the_same_keys() {
    let mut s = Session::new();
    s.open(GALLERY, EN);
    let own = at("menu-own-trigger", ".menu > button");
    assert_eq!(s.ax_of(&own).prop("hasPopup"), "menu");
    assert_eq!(s.ax_of(&own).prop("expanded"), "false");
    s.focus(&own);
    s.press("ArrowDown");
    wait_expanded(&s, &own, true);
    wait_focus_on_item(&s, "New recipe");
    s.press("End");
    assert_eq!(focused_item(&s), "Import recipes");
    s.press("Enter");
    wait_expanded(&s, &own, false);
    s.wait_until(
        "document.querySelector('[data-chosen]').dataset.chosen === 'import'",
        3000,
    );
    assert_eq!(s.focused().id, s.attr(&own, "id").unwrap());
    s.assert_clean();
}

#[test]
fn escape_in_a_menu_in_a_sheet_closes_only_the_menu() {
    let mut s = Session::new();
    s.open(GALLERY, EN);
    s.click("[data-open='menu-sheet']");
    s.wait_for("dialog[open]", 3000);
    let menu_trigger = "dialog[open] .menu-trigger";
    s.click(menu_trigger);
    wait_expanded(&s, menu_trigger, true);
    wait_focus_on_item(&s, "Edit");
    s.press("Escape");
    wait_expanded(&s, menu_trigger, false);
    s.sleep_ms(200);
    assert!(s.exists("dialog[open]"), "the sheet is still open");
    assert_eq!(s.focused().id, s.attr(menu_trigger, "id").unwrap());
    // A second Escape, with the menu closed, closes the sheet as before.
    s.press("Escape");
    s.wait_until("!document.querySelector('dialog[open]')", 3000);
    s.assert_clean();
}

#[test]
fn the_names_follow_the_pages_language_and_a_language_without_a_name_gets_the_built_in_one() {
    let mut s = Session::new();
    s.open(GALLERY, View::phone().lang("de"));
    assert_eq!(
        s.ax_of(&trigger("menu-end")).name,
        "More actions for Tomato soup",
        "the app's own name stays"
    );
    s.open_page(MAUD, View::phone().lang("de"));
    assert_eq!(
        s.ax_of(&at("menu-default-name", "summary")).name,
        "Weitere Aktionen"
    );
    s.open_page(MAUD, View::phone().lang("en"));
    assert_eq!(
        s.ax_of(&at("menu-default-name", "summary")).name,
        "More actions"
    );
}

// ---- the maud twin -------------------------------------------------------------------------------

fn open_maud(s: &mut Session, view: View) {
    s.open_page(MAUD, view);
    s.click(&at("menu-end", "summary"));
    s.wait_until(
        &format!(
            "document.querySelector({}).open",
            js_string(&at("menu-end", "details"))
        ),
        3000,
    );
}

#[test]
fn the_maud_menu_opens_by_its_summary_and_promises_no_keys() {
    let mut s = Session::new();
    s.open_page(MAUD, EN);
    let details = at("menu-end", "details.menu");
    let summary = at("menu-end", "summary");
    // Closed: the list is not shown, no role it cannot keep.
    assert!(!shown(&s, &at("menu-end", ".menu-list")));
    assert_eq!(s.count(&at("menu-end", "[role=menu], [role=menuitem]")), 0);
    let node = s.ax_of(&summary);
    assert_eq!(node.name, "More actions for Tomato soup");
    let b = bounds(&s, &summary);
    assert!(b.2 - b.0 >= 44.0 && b.3 - b.1 >= 44.0, "{b:?}");
    s.click(&summary);
    s.wait_until(
        &format!("document.querySelector({}).open", js_string(&details)),
        3000,
    );
    assert!(shown(&s, &at("menu-end", ".menu-list")));
    // Plain links and buttons: Tab goes through them, in order, and the disabled ones are no stop.
    s.focus(&summary);
    let mut stops = Vec::new();
    for _ in 0..2 {
        s.press("Tab");
        stops.push(s.focused().text);
    }
    assert_eq!(stops, vec!["Edit", "Delete"]);
    s.assert_clean();
}

#[test]
fn a_maud_menu_item_that_posts_reaches_the_server_with_its_hidden_field() {
    let mut s = Session::new();
    open_maud(&mut s, EN);
    s.click(&at("menu-end", "form .menu-item.danger"));
    s.wait_until("location.pathname === '/maud/forms'", 5000);
    s.wait_loaded(
        "document.querySelector(\"[data-state='posted']\") !== null",
        5000,
    );
    assert!(
        s.posted().iter().any(|row| row == "deleted=tomato-soup"),
        "{:?}",
        s.posted()
    );
    s.assert_clean();
}

#[test]
fn a_maud_menu_stays_inside_320_px_at_the_end_and_at_the_start_of_a_row() {
    let mut s = Session::new();
    for state in ["menu-end", "menu-start"] {
        s.open_page(MAUD, SMALL);
        s.click(&at(state, "summary"));
        s.wait_until(
            &format!(
                "document.querySelector({}).open",
                js_string(&at(state, "details"))
            ),
            3000,
        );
        let b = bounds(&s, &at(state, ".menu-list"));
        let w = viewport_width(&s);
        assert!(b.0 >= 0.0 && b.2 <= w, "{state}: {b:?} in {w}");
        s.assert_no_overflow();
    }
}

#[test]
fn a_disabled_maud_entry_is_no_stop_and_says_so() {
    let mut s = Session::new();
    open_maud(&mut s, EN);
    let archive = at("menu-end", "form .menu-item:disabled");
    assert_eq!(s.count(&archive), 1);
    let share = at("menu-end", "span.menu-item[aria-disabled='true']");
    assert_eq!(s.count(&share), 1);
    assert_eq!(s.count(&at("menu-end", "span.menu-item[href]")), 0);
    assert_eq!(style_of(&s, &share, "cursor"), "not-allowed");
}

// ---- contrast on every palette ----------------------------------------------------------------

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

#[test]
fn the_items_read_at_their_ratio_in_every_palette_and_scheme() {
    let mut s = Session::new();
    for palette in Palette::ALL {
        for dark in [false, true] {
            let view = View::new(390).palette(palette.name()).lang("en");
            let view = if dark { view.dark() } else { view.light() };
            for gallery in [true, false] {
                let (list, danger, plain) = if gallery {
                    s.open(GALLERY, view);
                    s.click(&trigger(END));
                    wait_expanded(&s, &trigger(END), true);
                    (
                        list(END),
                        at(END, ".menu-item.danger"),
                        at(END, ".menu-item:nth-child(1)"),
                    )
                } else {
                    s.open_page(MAUD, view);
                    s.click(&at(END, "summary"));
                    s.wait_until(
                        &format!(
                            "document.querySelector({}).open",
                            js_string(&at(END, "details"))
                        ),
                        3000,
                    );
                    (
                        at(END, ".menu-list"),
                        at(END, ".menu-item.danger"),
                        at(END, ".menu-item:nth-child(1)"),
                    )
                };
                let what = |x: &str| {
                    format!(
                        "{} {} {x}",
                        view.slug(),
                        if gallery { "leptos" } else { "maud" }
                    )
                };
                let surface = colour(&s, &list, "background-color");
                assert_text_contrast(palette, colour(&s, &plain, "color"), surface, &what("item"));
                assert_text_contrast(
                    palette,
                    colour(&s, &danger, "color"),
                    surface,
                    &what("danger item"),
                );
                // The trigger of an open menu: its icon on the fill.
                let trigger_sel = if gallery {
                    trigger(END)
                } else {
                    at(END, "summary")
                };
                assert_text_contrast(
                    palette,
                    colour(&s, &trigger_sel, "color"),
                    colour(&s, &trigger_sel, "background-color"),
                    &what("open trigger"),
                );
                // A hovered or focused item: its text on the hover fill.
                let hover_fill = {
                    s.hover(&plain);
                    colour(&s, &plain, "background-color")
                };
                assert_text_contrast(
                    palette,
                    colour(&s, &plain, "color"),
                    hover_fill,
                    &what("hovered item"),
                );
            }
        }
    }
}

#[test]
fn forced_colors_keep_the_menu_visible() {
    let mut s = Session::new();
    s.forced_colors(true);
    open_menu(&mut s, EN);
    // The border and the focus are system colours, not the theme's tokens.
    assert_ne!(style_of(&s, &list(END), "border-top-style"), "none");
    s.press("ArrowDown");
    assert_eq!(
        style_of(&s, &at(END, ".menu-item:nth-child(2)"), "outline-style"),
        "solid"
    );
    s.screenshot("menu-forced-colors");
    s.assert_clean();
}

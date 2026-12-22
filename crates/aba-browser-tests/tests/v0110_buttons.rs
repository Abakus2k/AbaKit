//! 0.11.0: buttons, menus and loading more, in headless Chrome under the production CSP
//! (`/widgets/buttons-v0110`, `/widgets/menu-v0110`, `/widgets/load-failed` and the maud twins on
//! `/maud/v0110-buttons`): the count on an icon button, a link with a face of its own, busy
//! controls that keep the focus and take no press, a file read that ends after its view is gone, a
//! next page that fails to load, and the menu's links, choices, history and focus.

use aba_browser_tests::{Session, View, js_string};

const EN: View = View::phone().lang("en");
const SMALL: View = View::small_phone().lang("en");
const BUTTONS: &str = "/widgets/buttons-v0110";
const MENU: &str = "/widgets/menu-v0110";
const LOAD: &str = "/widgets/load-failed";
const MAUD: &str = "/maud/v0110-buttons";

fn at(state: &str, rest: &str) -> String {
    format!("[data-state='{state}'] {rest}")
}

/// The value of a JavaScript expression about the element at `selector`, named `e` in it.
fn about<T: serde::de::DeserializeOwned>(s: &Session, selector: &str, expression: &str) -> T {
    s.eval(&format!(
        "(() => {{ const e = document.querySelector({}); return {expression}; }})()",
        js_string(selector)
    ))
}

/// Clicks from a script: the focus stays where it is.
fn script_click(s: &Session, selector: &str) {
    let _: bool = about(s, selector, "(e.click(), true)");
}

fn focused_id(s: &Session) -> String {
    s.eval("document.activeElement.id || document.activeElement.tagName.toLowerCase()")
}

fn data(s: &Session, selector: &str, name: &str) -> String {
    s.attr(selector, &format!("data-{name}"))
        .unwrap_or_default()
}

fn wait_data(s: &Session, selector: &str, name: &str, want: &str) {
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('data-{name}') === {}",
            js_string(selector),
            js_string(want)
        ),
        4000,
    );
}

// ---- the pages ---------------------------------------------------------------------------------

#[test]
fn the_button_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page(BUTTONS);
    for view in View::all() {
        s.open_page(MAUD, view);
        s.assert_clean();
        s.assert_no_overflow();
        s.screenshot(&format!("maud-buttons-v0110-{}", view.slug()));
    }
}

#[test]
fn the_menu_and_the_failing_list_are_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page(MENU);
    s.check_page(LOAD);
}

// ---- the count on an icon button ---------------------------------------------------------------

#[test]
fn a_count_is_shown_and_said_and_a_description_is_apart_from_the_name() {
    let mut s = Session::new();
    s.open(BUTTONS, SMALL);
    // At 0: no badge, the plain name.
    assert!(!s.exists("#make .icon-badge"));
    let node = s.ax_of("#make");
    assert_eq!(node.name, "Make a picture");
    assert_eq!(node.description, "Hold for the settings.");
    s.click("#make");
    s.wait_for("#make .icon-badge", 3000);
    assert_eq!(s.text("#make .icon-badge"), "1");
    let node = s.ax_of("#make");
    assert_eq!(node.name, "Make a picture, 1 waiting");
    assert_eq!(node.description, "Hold for the settings.");
    // Above 99 the corner says "99+", the name the number; the app's own words.
    assert_eq!(s.text("#many .icon-badge"), "99+");
    assert_eq!(s.ax_of("#many").name, "Pictures, 120 pictures to come");
    s.click("#many");
    s.wait_until(
        "document.querySelector('#many').getAttribute('aria-label') === 'Pictures, 121 pictures to come'",
        3000,
    );
    // The count stands in the upper end corner, inside the button, which keeps its 44 px; the
    // drawing stays in the middle.
    let [bw, bh, inside, corner, centred]: [f64; 5] = about(
        &s,
        "#many",
        "(() => { const b = e.getBoundingClientRect(), \
         c = e.querySelector('.icon-badge').getBoundingClientRect(), \
         i = e.querySelector('svg').getBoundingClientRect(); \
         return [b.width, b.height, \
           +(c.left >= b.left - 0.5 && c.right <= b.right + 0.5 && c.top >= b.top - 0.5), \
           +(c.top < b.top + b.height / 3 && c.right > b.right - 4), \
           +(Math.abs(i.left + i.width / 2 - b.left - b.width / 2) < 1.5 && \
             Math.abs(i.top + i.height / 2 - b.top - b.height / 2) < 1.5)]; })()",
    );
    assert_eq!((bw, bh), (44.0, 44.0));
    assert_eq!((inside, corner, centred), (1.0, 1.0, 1.0));
    s.screenshot("badge-320");
    // Empty again: the badge and its words go.
    s.click("#empty");
    s.wait_until("!document.querySelector('#make .icon-badge')", 3000);
    assert_eq!(s.ax_of("#make").name, "Make a picture");
    s.assert_clean();
    s.open(BUTTONS, View::phone().lang("de"));
    s.click("#make");
    s.wait_until(
        "document.querySelector('#make').getAttribute('aria-label') === 'Make a picture, 1 wartend'",
        3000,
    );
}

// ---- a link with a face of its own -------------------------------------------------------------

#[test]
fn a_link_face_keeps_its_name_wraps_and_follows_its_address() {
    let mut s = Session::new();
    s.open(BUTTONS, SMALL);
    let node = s.ax_of("#face");
    assert_eq!(node.role, "link");
    assert_eq!(
        node.name,
        "Centre of mass l SP of a long calculation with a name that does not fit"
    );
    // Running text: the index is beside its symbol, not a part of a row of its own.
    assert_eq!(
        about::<String>(&s, "#face > span", "getComputedStyle(e).display"),
        "block"
    );
    let [height, lines, overflow]: [f64; 3] = about(
        &s,
        "#face",
        "(() => { const t = e.querySelector('span'); \
         const r = document.createRange(); r.selectNodeContents(t); \
         return [e.getBoundingClientRect().height, \
           Math.round(t.getBoundingClientRect().height / parseFloat(getComputedStyle(t).lineHeight || '20')), \
           e.scrollWidth - e.clientWidth]; })()",
    );
    assert!(height >= 52.0 && lines >= 2.0, "{height} {lines}");
    assert!(overflow <= 0.0, "{overflow}");
    s.assert_no_overflow();
    s.screenshot("link-face-320");
    assert_eq!(s.attr("#face", "href").as_deref(), Some("#one"));
    s.click("#turn");
    s.wait_until(
        "document.querySelector('#face').getAttribute('href') === '#two'",
        3000,
    );
    // The keyboard reaches it and the ring shows.
    s.focus("#turn");
    s.press("Shift+Tab");
    assert_eq!(focused_id(&s), "face");
    assert_ne!(
        about::<String>(&s, "#face", "getComputedStyle(e).outlineStyle"),
        "none"
    );
    s.assert_clean();
}

// ---- busy --------------------------------------------------------------------------------------

#[test]
fn a_busy_submit_button_keeps_the_focus_and_sends_nothing_twice() {
    let mut s = Session::new();
    s.open(BUTTONS, EN);
    s.focus("#save");
    s.press("Enter");
    wait_data(&s, "#busy-log", "sent", "1");
    s.wait_for("#save[aria-busy='true'][aria-disabled='true']", 3000);
    s.sleep_ms(200);
    assert_eq!(focused_id(&s), "save", "busy keeps the focus");
    assert!(s.attr("#save", "disabled").is_none());
    let node = s.ax_of("#save");
    assert_eq!(node.prop("disabled"), "true");
    // Enter, Space, a click and the form's own Enter in a field: nothing more.
    s.press("Enter");
    s.press(" ");
    s.click("#save");
    s.focus("#name");
    s.press("Enter");
    s.sleep_ms(200);
    assert_eq!(data(&s, "#busy-log", "sent"), "1");
    assert_eq!(data(&s, "#busy-log", "presses"), "1");
    s.focus("#save");
    script_click(&s, "#finish");
    s.wait_until(
        "!document.querySelector('#save').hasAttribute('aria-disabled')",
        3000,
    );
    assert_eq!(focused_id(&s), "save");
    s.press("Enter");
    wait_data(&s, "#busy-log", "sent", "2");
    s.assert_clean();
}

#[test]
fn a_busy_icon_button_takes_no_press_and_no_long_press() {
    let mut s = Session::new();
    s.open(BUTTONS, EN);
    s.focus("#upload");
    script_click(&s, "#start");
    s.wait_for("#upload[aria-busy='true'] .spinner", 3000);
    assert_eq!(focused_id(&s), "upload");
    s.press("Enter");
    s.press(" ");
    s.press("Shift+F10");
    s.click("#upload");
    s.sleep_ms(200);
    assert_eq!(data(&s, "#busy-log", "presses"), "0");
    assert_eq!(data(&s, "#busy-log", "holds"), "0");
    script_click(&s, "#finish");
    s.wait_until("!document.querySelector('#upload .spinner')", 3000);
    s.press("Shift+F10");
    wait_data(&s, "#busy-log", "holds", "1");
    s.press("Enter");
    wait_data(&s, "#busy-log", "presses", "1");
    s.assert_clean();
}

/// The three file controls of the busy state: the picker, the text button and the drop zone.
const INPUTS: [&str; 3] = [
    "[data-state='busy'] label.btn.file-btn:nth-of-type(1) input",
    "[data-state='busy'] label.btn.file-btn:nth-of-type(2) input",
    "[data-state='busy'] .file-drop input",
];

#[test]
fn a_busy_file_control_keeps_the_focus_and_opens_no_chooser() {
    let mut s = Session::new();
    s.open(BUTTONS, EN);
    // Every click on a file input, kept: afterwards it says whether its default (the chooser)
    // was off.
    let _: bool = s.eval(
        "(window.__clicks = [], addEventListener('click', e => { \
         if (e.target.type === 'file') window.__clicks.push(e); }, true), true)",
    );
    for input in INPUTS {
        s.focus(input);
        script_click(&s, "#start");
        s.wait_until(
            &format!(
                "document.querySelector({}).getAttribute('aria-disabled') === 'true'",
                js_string(input)
            ),
            3000,
        );
        s.sleep_ms(150);
        assert!(
            about::<bool>(&s, input, "document.activeElement === e && !e.disabled"),
            "{input} keeps the focus"
        );
        s.press("Enter");
        s.press(" ");
        script_click(&s, input);
        script_click(&s, "#finish");
        s.wait_until(
            &format!(
                "!document.querySelector({}).hasAttribute('aria-disabled')",
                js_string(input)
            ),
            3000,
        );
    }
    let off: Vec<bool> = s.eval("window.__clicks.map(e => e.defaultPrevented)");
    assert!(off.len() >= 3 && off.iter().all(|off| *off), "{off:?}");
    // Free again: the click is the chooser's.
    script_click(&s, INPUTS[0]);
    assert!(!s.eval::<bool>("window.__clicks.at(-1).defaultPrevented"));
    s.assert_clean();
}

#[test]
fn a_read_that_ends_after_its_view_is_gone_does_no_harm() {
    let mut s = Session::new();
    s.open(BUTTONS, EN);
    // Every read takes 600 ms.
    let _: bool = s.eval(
        "(() => { const bytes = Blob.prototype.arrayBuffer; \
         Blob.prototype.arrayBuffer = function () { \
           return new Promise(done => setTimeout(() => done(bytes.call(this)), 600)); }; \
         const text = FileReader.prototype.readAsText; \
         FileReader.prototype.readAsText = function (file) { \
           setTimeout(() => text.call(this, file), 600); }; \
         return true; })()",
    );
    let pick = |s: &Session, selector: &str| {
        let _: bool = about(
            s,
            selector,
            "(() => { const d = new DataTransfer(); \
             d.items.add(new File(['abc'], 'a.txt', { type: 'text/plain' })); e.files = d.files; \
             e.dispatchEvent(new Event('change', { bubbles: true })); return true; })()",
        );
    };
    let drop = "#closing .file-drop input";
    let button = "#closing .file-btn input";
    // Left open, both reads arrive.
    pick(&s, drop);
    pick(&s, button);
    wait_data(&s, "#got", "got", "2");
    // Closed while they run.
    pick(&s, drop);
    pick(&s, button);
    script_click(&s, "#close-part");
    s.wait_until("!document.querySelector('#closing')", 3000);
    s.sleep_ms(1200);
    assert_eq!(data(&s, "#got", "got"), "2");
    s.assert_clean();
}

// ---- loading more ------------------------------------------------------------------------------

#[test]
fn a_failed_load_is_asked_for_once_and_offers_another_try() {
    let mut s = Session::new();
    s.open(LOAD, EN);
    wait_data(&s, "#load-log", "calls", "1");
    s.wait_until(
        "document.querySelector('.scroll-more-btn').textContent.trim() === 'Try again'",
        3000,
    );
    s.sleep_ms(1000);
    assert_eq!(data(&s, "#load-log", "calls"), "1", "no retry by itself");
    s.screenshot("load-failed");
    s.click(".scroll-more-btn");
    wait_data(&s, "#load-log", "calls", "2");
    s.sleep_ms(600);
    assert_eq!(data(&s, "#load-log", "calls"), "2");
    s.click("#mend");
    s.click(".scroll-more-btn");
    s.wait_until(
        "Number(document.querySelector('#load-log').getAttribute('data-rows')) > 30",
        4000,
    );
    s.assert_clean();
}

#[test]
fn a_failure_the_app_takes_back_asks_again() {
    let mut s = Session::new();
    s.open(LOAD, View::phone().lang("de"));
    wait_data(&s, "#load-log", "calls", "1");
    s.wait_until(
        "document.querySelector('.scroll-more-btn').textContent.trim() === 'Erneut versuchen'",
        3000,
    );
    s.click("#mend");
    s.sleep_ms(300);
    assert_eq!(data(&s, "#load-log", "calls"), "1");
    s.click("#forget");
    s.wait_until(
        "Number(document.querySelector('#load-log').getAttribute('data-rows')) > 30",
        4000,
    );
    s.assert_clean();
}

// ---- the menu ----------------------------------------------------------------------------------

const ALL: &str = "[data-state='menu-all'] .menu-trigger";
const OFF: &str = "[data-state='menu-off'] .menu-trigger";

fn open_menu(s: &Session, trigger: &str) {
    s.click(trigger);
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('aria-expanded') === 'true'",
            js_string(trigger)
        ),
        3000,
    );
    // The history entry and the focus are set a moment later.
    s.sleep_ms(150);
}

fn wait_closed(s: &Session, trigger: &str) {
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('aria-expanded') === 'false'",
            js_string(trigger)
        ),
        3000,
    );
}

fn choose(s: &Session, label: &str) {
    let _: bool = s.eval(&format!(
        "([...document.querySelectorAll(\"[data-state='menu-all'] .menu-item\")]\
         .find(i => i.textContent.trim() === {}).click(), true)",
        js_string(label)
    ));
}

fn chosen(s: &Session) -> String {
    s.attr("[data-chosen]", "data-chosen").unwrap_or_default()
}

fn address(s: &Session) -> String {
    s.eval("location.pathname + location.search")
}

fn back(s: &Session) {
    let _: bool = s.eval("(history.back(), true)");
}

#[test]
fn closing_the_menu_leaves_the_page_where_it_was_scrolled() {
    let mut s = Session::new();
    s.open(MENU, EN.height(400));
    let at_y = |s: &Session| -> f64 { s.eval("scrollY") };
    let mode = "history.scrollRestoration";
    for close in ["escape", "back"] {
        let _: bool = s.eval("(scrollTo(0, 0), true)");
        open_menu(&s, ALL);
        s.sleep_ms(200);
        let _: bool = s.eval("(scrollBy(0, 250), true)");
        s.sleep_ms(200);
        let before = at_y(&s);
        match close {
            "escape" => s.press("Escape"),
            _ => back(&s),
        }
        wait_closed(&s, ALL);
        s.sleep_ms(400);
        assert_eq!(at_y(&s), before, "{close}");
        assert_eq!(s.eval::<String>(mode), "auto", "{close}");
    }
    // A choice that navigates leaves the new entry as any other.
    open_menu(&s, ALL);
    choose(&s, "Next page");
    s.wait_until("location.search.includes('page=2')", 3000);
    assert_eq!(s.eval::<String>(mode), "auto");
    s.assert_clean();
}

#[test]
fn back_closes_the_menu_and_stays_on_the_page() {
    let mut s = Session::new();
    s.open(MENU, EN);
    let here = address(&s);
    open_menu(&s, ALL);
    back(&s);
    wait_closed(&s, ALL);
    s.sleep_ms(300);
    assert_eq!(address(&s), here);
    assert!(s.eval::<bool>("document.activeElement.classList.contains('menu-trigger')"));
    // Closed from the page, its history entry is gone too.
    open_menu(&s, ALL);
    assert!(s.eval::<bool>("String(history.state).startsWith('aba-layer:')"));
    s.press("Escape");
    wait_closed(&s, ALL);
    s.wait_until("!String(history.state).startsWith('aba-layer:')", 3000);
    assert_eq!(address(&s), here);
    s.assert_clean();
}

#[test]
fn another_menus_trigger_moves_the_layer_to_that_menu() {
    let mut s = Session::new();
    s.open(MENU, EN);
    let here = address(&s);
    open_menu(&s, ALL);
    s.click(OFF);
    wait_closed(&s, ALL);
    s.sleep_ms(400);
    assert_eq!(s.attr(OFF, "aria-expanded").as_deref(), Some("true"));
    back(&s);
    wait_closed(&s, OFF);
    s.sleep_ms(300);
    assert_eq!(address(&s), here);
    s.assert_clean();
}

#[test]
fn a_choice_may_navigate_or_open_a_sheet() {
    let mut s = Session::new();
    s.open(MENU, EN);
    open_menu(&s, ALL);
    choose(&s, "Next page");
    s.wait_until("location.search === '?page=2'", 3000);
    s.sleep_ms(600);
    assert_eq!(address(&s), "/widgets/menu-v0110?page=2");
    assert_eq!(chosen(&s), "next");

    s.open(MENU, EN);
    let here = address(&s);
    open_menu(&s, ALL);
    choose(&s, "Delete");
    s.wait_for("dialog.sheet[open]", 3000);
    s.sleep_ms(600);
    assert!(s.exists("dialog.sheet[open]"), "the sheet stays open");
    back(&s);
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 3000);
    assert_eq!(address(&s), here);
    s.assert_clean();
}

#[test]
fn a_choice_at_once_runs_inside_the_click_and_any_other_after_the_step_back() {
    let mut s = Session::new();
    s.open(MENU, EN);
    for (label, at_the_step_back) in [("Edit", ""), ("Copy", "copy")] {
        open_menu(&s, ALL);
        let _: bool = s.eval(
            "(addEventListener('popstate', () => { window.__seen = \
             document.querySelector('[data-chosen]').getAttribute('data-chosen'); }, \
             { once: true }), true)",
        );
        choose(&s, label);
        s.wait_until("window.__seen !== undefined", 3000);
        assert_eq!(
            s.eval::<String>("window.__seen"),
            at_the_step_back,
            "{label}"
        );
        s.wait_until(
            &format!(
                "document.querySelector('[data-chosen]').getAttribute('data-chosen') === {}",
                js_string(&label.to_lowercase())
            ),
            3000,
        );
        s.open(MENU, EN);
    }
    s.assert_clean();
}

#[test]
fn a_link_item_is_followed_by_the_router_with_a_click_enter_and_space() {
    let mut s = Session::new();
    for key in ["", "Enter", " "] {
        s.open(MENU, EN);
        let _: bool = s.eval("(window.__same = true, true)");
        open_menu(&s, ALL);
        if key.is_empty() {
            choose(&s, "All buttons");
        } else {
            s.press("ArrowDown");
            s.press("ArrowDown");
            assert_eq!(s.focused().text, "All buttons");
            s.press(key);
        }
        s.wait_until("location.pathname === '/widgets/buttons-v0110'", 3000);
        s.wait_for("#make", 3000);
        s.sleep_ms(600);
        assert_eq!(address(&s).split('?').next(), Some(BUTTONS), "{key}");
        assert!(
            s.eval::<bool>("window.__same === true"),
            "{key}: not a new document"
        );
        // Back returns to the menu's page, not to a layer of it.
        back(&s);
        s.wait_until("location.pathname === '/widgets/menu-v0110'", 3000);
    }
    s.assert_clean();
}

#[test]
fn a_menu_says_which_choice_is_made_and_skips_a_link_that_is_off() {
    let mut s = Session::new();
    s.open(MENU, EN);
    open_menu(&s, ALL);
    let choice = |label: &str| {
        s.ax_tree()
            .into_iter()
            .find(|n| n.role == "menuitemradio" && n.name == label)
            .unwrap_or_else(|| panic!("no choice {label}"))
            .prop("checked")
    };
    assert_eq!(choice("By name"), "true");
    assert_eq!(choice("By date"), "false");
    // Down from the link: the link that is off is no stop.
    s.press("ArrowDown");
    s.press("ArrowDown");
    s.press("ArrowDown");
    assert_eq!(s.focused().text, "By name");
    s.screenshot("menu-choices");
    s.press("ArrowDown");
    s.press("Enter");
    wait_closed(&s, ALL);
    open_menu(&s, ALL);
    assert_eq!(choice("By date"), "true");
    assert_eq!(choice("By name"), "false");
    s.assert_clean();
}

#[test]
fn the_focus_leaving_closes_the_menu() {
    let mut s = Session::new();
    s.open(MENU, EN);
    // Nothing to choose: the focus stays on the trigger, Tab moves on and the menu goes.
    open_menu(&s, OFF);
    assert!(s.eval::<bool>("document.activeElement.classList.contains('menu-trigger')"));
    s.press("Tab");
    assert_eq!(focused_id(&s), "after");
    wait_closed(&s, OFF);
    // The same when a script moves the focus away.
    open_menu(&s, ALL);
    s.focus("#after");
    wait_closed(&s, ALL);
    assert_eq!(focused_id(&s), "after", "the focus is not pulled back");
    s.assert_clean();
}

#[test]
fn back_closes_a_menu_in_a_sheet_and_leaves_the_sheet() {
    let mut s = Session::new();
    s.open(MENU, EN);
    let here = address(&s);
    s.click("[data-state='menu-in-sheet'] .btn");
    s.wait_for("dialog.sheet[open] .menu-trigger", 3000);
    s.sleep_ms(200);
    open_menu(&s, "dialog.sheet[open] .menu-trigger");
    back(&s);
    wait_closed(&s, "dialog.sheet[open] .menu-trigger");
    s.sleep_ms(300);
    assert!(s.exists("dialog.sheet[open]"));
    back(&s);
    s.wait_until("!document.querySelector('dialog.sheet[open]')", 3000);
    assert_eq!(address(&s), here);
    s.assert_clean();
}

// ---- the maud twins ----------------------------------------------------------------------------

#[test]
fn the_maud_twins_say_the_same() {
    let mut s = Session::new();
    s.open_page(MAUD, EN);
    let many = at("maud-badge", ".icon-btn:nth-child(2)");
    assert_eq!(s.ax_of(&many).name, "Pictures, 250 waiting");
    assert_eq!(s.text(&format!("{many} .icon-badge")), "99+");
    let make = at("maud-badge", ".icon-btn:nth-child(1)");
    assert_eq!(s.ax_of(&make).description, "Hold for the settings.");
    let off = s.ax_of(&at("maud-off", "span.btn"));
    assert_eq!((off.role.as_str(), off.name.as_str()), ("link", "Next"));
    assert_eq!(off.prop("disabled"), "true");
    assert_eq!(
        about::<String>(
            &s,
            &at("maud-off", "span.btn"),
            "getComputedStyle(e).opacity"
        ),
        "0.55"
    );
    let face = s.ax_of(&at("maud-face", "a.btn"));
    assert_eq!(face.name, "Centre of mass l SP of a long calculation");
    s.open_page(MAUD, SMALL);
    s.assert_no_overflow();
    s.screenshot("maud-buttons-v0110-320");
    s.click(&at("maud-choices", "summary"));
    assert!(s.eval::<bool>(
        "document.querySelector(\"[data-state='maud-choices'] a[aria-current='true']\").checkVisibility()"
    ));
    s.screenshot("maud-menu-choices");
    s.assert_clean();
}

// ---- what the review of 0.11.0 found ----------------------------------------------------------

#[test]
fn a_press_outside_an_open_menu_lands_where_it_leads() {
    let mut s = Session::new();
    // Tall enough that the list opens below its trigger, clear of what is above.
    s.open(MENU, EN.height(1400));
    let here = address(&s);
    // A press whose click comes at once, as a tap-to-click or a slow phone gives it: the press,
    // the turns of the page's own work, then the release, with no time for the history between.
    let quick_press = |s: &Session, selector: &str| {
        let _: bool = s.eval(&format!(
            "(() => {{ const t = document.querySelector({}); \
             const at = type => t.dispatchEvent(new PointerEvent(type, {{ bubbles: true, isPrimary: true }})); \
             at('pointerdown'); let turns = 0; \
             const next = () => {{ if (++turns < 40) queueMicrotask(next); else {{ at('pointerup'); t.click(); }} }}; \
             queueMicrotask(next); return true; }})()",
            js_string(selector)
        ));
    };
    // A button that opens a sheet, which is a layer of the history of its own.
    open_menu(&s, ALL);
    quick_press(&s, "#outside-sheet");
    wait_closed(&s, ALL);
    s.sleep_ms(700);
    assert!(s.exists("dialog[open]"), "the sheet stays open");
    back(&s);
    s.wait_until("!document.querySelector('dialog[open]')", 3000);
    s.sleep_ms(300);
    assert_eq!(address(&s), here);
    // A link of the router.
    open_menu(&s, ALL);
    quick_press(&s, "#outside-link");
    s.sleep_ms(700);
    let there = address(&s);
    assert!(there.starts_with("/widgets/buttons-v0110"), "{there}");
    // And a real click, with the mouse, on a control outside.
    s.open(MENU, EN.height(1400));
    open_menu(&s, ALL);
    s.click("#outside-sheet");
    wait_closed(&s, ALL);
    s.sleep_ms(700);
    assert!(s.exists("dialog[open]"), "the sheet stays open");
    s.assert_clean();
}

#[test]
fn a_choice_is_not_lost_when_the_items_are_made_again_on_its_way() {
    let mut s = Session::new();
    s.open(MENU, EN);
    let choose_and_rebuild = |s: &Session, label: &str| {
        let _: bool = s.eval(&format!(
            "([...document.querySelectorAll(\"[data-state='menu-all'] .menu-item\")]\
             .find(i => i.textContent.trim() === {}).click(), \
             document.getElementById('rebuild').click(), true)",
            js_string(label)
        ));
    };
    open_menu(&s, ALL);
    choose_and_rebuild(&s, "Edit");
    s.wait_until(
        "document.querySelector('[data-chosen]').getAttribute('data-chosen') === 'edit'",
        3000,
    );
    // A link whose element was replaced meanwhile is followed all the same.
    s.sleep_ms(300);
    open_menu(&s, ALL);
    choose_and_rebuild(&s, "All buttons");
    s.wait_until("location.pathname === '/widgets/buttons-v0110'", 3000);
    s.assert_clean();
}

#[test]
fn closing_a_sheet_leaves_the_page_where_it_was_scrolled() {
    let mut s = Session::new();
    s.open(MENU, EN.height(400));
    let at_y = |s: &Session| -> f64 { s.eval("scrollY") };
    let mode = "history.scrollRestoration";
    for close in ["escape", "back"] {
        let _: bool = s.eval("(scrollTo(0, 0), true)");
        script_click(&s, "#outside-sheet");
        s.wait_until("!!document.querySelector('dialog[open]')", 3000);
        s.sleep_ms(200);
        let _: bool = s.eval("(scrollBy(0, 250), true)");
        s.sleep_ms(200);
        let before = at_y(&s);
        assert!(before > 0.0, "the page scrolls behind the sheet");
        match close {
            "escape" => s.press("Escape"),
            _ => back(&s),
        }
        s.wait_until("!document.querySelector('dialog[open]')", 3000);
        s.sleep_ms(400);
        assert_eq!(at_y(&s), before, "{close}");
        assert_eq!(s.eval::<String>(mode), "auto", "{close}");
    }
    s.assert_clean();
}

#[test]
fn a_busy_trigger_opens_nothing_from_the_keyboard() {
    let mut s = Session::new();
    s.open(MENU, EN);
    let _: bool = s.eval(&format!(
        "(document.querySelector({}).setAttribute('aria-disabled', 'true'), true)",
        js_string(ALL)
    ));
    s.focus(ALL);
    s.press("ArrowDown");
    s.press("ArrowUp");
    s.sleep_ms(300);
    assert_eq!(s.attr(ALL, "aria-expanded").as_deref(), Some("false"));
    s.assert_clean();
}

#[test]
fn a_failed_load_and_a_new_tab_are_said() {
    let mut s = Session::new();
    s.open(LOAD, EN);
    let said = ".scroll-more [role=status]";
    s.wait_until(
        "document.querySelector('.scroll-more [role=status]')?.textContent === 'Loading more did not work.'",
        3000,
    );
    assert_eq!(s.count(said), 1);
    s.open("/widgets/buttons", EN);
    let ax = s.ax_of("a[target='_blank']");
    assert_eq!(ax.name, "Docs (opens in a new tab)");
    s.assert_clean();
}

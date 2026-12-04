//! Owner: flows (the 0.5.0 wave; docs/conventions.md, sections 10 and 13). The browser tests of
//! this worker's 0.5.0 additions (message pages, load view, offline note, settings sections and their maud twins, app frame, editor frame, image picker): the gallery pages and the maud pages
//! in headless Chrome under the production CSP, with `Session::new()` and `check_page` (320, 390
//! and 1280 px, light and dark), then the behaviour (keyboard, focus, names in the accessibility
//! tree), as tests/w2_widgets.rs does. Each test fails without the change it covers.

use aba_browser_tests::{Session, View, js_string};
use aba_kit::ui::Icon;

/// The gallery pages this worker added (bare pages with their own frame) or gave new states.
const PAGES: [&str; 8] = [
    "app-frame-full-screen",
    "app-frame-toasts",
    "message-page",
    "load-view",
    "offline-note",
    "settings",
    "editor",
    "image-picker",
];

/// The maud gallery pages this worker added.
const MAUD_PAGES: [&str; 2] = ["flows-messages", "flows-settings"];

/// A 1 x 1 px PNG, base64 (the gallery's "server copy" is the same picture as a data URL).
const PNG: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";

/// The section of a state on the open page.
fn st(name: &str) -> String {
    format!("[data-state='{name}']")
}

/// An attribute that must be there.
fn attr(s: &Session, selector: &str, name: &str) -> String {
    s.attr(selector, name)
        .unwrap_or_else(|| panic!("{selector} has no {name}"))
}

/// Puts a file into a file input as a person picking it does (DataTransfer) and fires `change`.
fn pick_file(s: &Session, input: &str, base64: &str, name: &str, mime: &str) {
    let ok: bool = s.eval(&format!(
        "(() => {{
            const input = document.querySelector({input});
            const bytes = Uint8Array.from(atob({data}), c => c.charCodeAt(0));
            const dt = new DataTransfer();
            dt.items.add(new File([bytes], {name}, {{ type: {mime} }}));
            input.files = dt.files;
            input.dispatchEvent(new Event('change', {{ bubbles: true }}));
            return true;
        }})()",
        input = js_string(input),
        data = js_string(base64),
        name = js_string(name),
        mime = js_string(mime),
    ));
    assert!(ok);
}

/// Waits until the `data-<name>` attribute of `selector` is `want`.
fn wait_data(s: &Session, selector: &str, name: &str, want: &str) {
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute({}) === {}",
            js_string(selector),
            js_string(&format!("data-{name}")),
            js_string(want)
        ),
        5_000,
    );
}

/// The number in the `data-retries` attribute of `selector`.
fn retries(s: &Session, selector: &str) -> u32 {
    attr(s, selector, "data-retries").parse().expect("a count")
}

/// A maud page in every view of `View::all()` and in English: clean, no overflow, a heading.
fn check_maud_page(s: &mut Session, slug: &str) {
    let path = format!("/maud/{slug}");
    let mut views = View::all();
    views.push(View::small_phone().lang("en"));
    for view in views {
        s.open_page(&path, view);
        s.assert_clean();
        s.assert_no_overflow();
        assert!(s.exists("main#main h1"), "{path} has no h1");
        s.screenshot(&format!("{slug}-{}", view.slug()));
    }
}

#[test]
fn every_new_page_is_clean_in_every_view() {
    let mut s = Session::new();
    for page in PAGES {
        let path = format!("/flows/{page}");
        s.check_page(&path);
        s.open(&path, View::small_phone().lang("en"));
        s.assert_clean();
        s.assert_no_overflow();
    }
    for slug in MAUD_PAGES {
        check_maud_page(&mut s, slug);
    }
    // The maud gallery's index lists the new pages.
    s.open_page("/maud", View::phone().lang("en"));
    for slug in MAUD_PAGES {
        assert!(
            s.exists(&format!("a[href^='/maud/{slug}']")),
            "the index has no link to {slug}"
        );
    }
}

/// The message page's 0.5 states, on the Leptos gallery or the maud page (`prefix` names the
/// state in front of each name: "" there, "message-" here).
fn check_message_states(s: &Session, prefix: &str) {
    let secondary = st(&format!("{prefix}secondary"));
    let links: Vec<String> = s.eval(&format!(
        "[...document.querySelectorAll({})].map(a => a.className + ' ' + a.textContent.trim())",
        js_string(&format!("{secondary} .btn-row a"))
    ));
    assert_eq!(links.len(), 2, "{links:?}");
    assert!(links[0].starts_with("btn primary"), "{links:?}");
    assert!(
        links[1].starts_with("btn ") && !links[1].contains("primary"),
        "{links:?}"
    );
    let no_home = st(&format!("{prefix}no-home-extra"));
    assert!(
        !s.exists(&format!("{no_home} .btn-row")),
        "a start page links nowhere"
    );
    assert!(!s.exists(&format!("{no_home} a")));
    assert_eq!(s.count(&format!("{no_home} .message-page > p")), 2);
    assert_eq!(
        attr(s, &format!("{no_home} .message-page > svg path"), "d"),
        Icon::Info.paths()[0],
        "the icon asked for, not the kind's"
    );
    s.assert_ax("heading", "Personal data is off");
}

#[test]
fn a_message_page_has_a_second_way_out_or_none() {
    let mut s = Session::new();
    s.open("/flows/message-page", View::phone().lang("en"));
    check_message_states(&s, "");
    s.assert_ax("link", "Back to today");
    s.screenshot("message-secondary-no-home");
    s.assert_clean();
    // The maud twin, the same way.
    s.open_page("/maud/flows-messages", View::phone().lang("en"));
    check_message_states(&s, "message-");
    s.assert_ax("link", "Back to the gallery");
    let only = st("message-no-home-secondary");
    assert_eq!(s.count(&format!("{only} .btn-row a")), 1);
    assert!(!s.exists(&format!("{only} .btn.primary")));
    s.assert_clean();
}

#[test]
fn the_load_view_says_its_retry_and_offers_the_apps_actions() {
    let mut s = Session::new();
    s.open("/flows/load-view", View::phone().lang("en"));
    let failed = st("failed-actions");
    assert_eq!(s.ax_of(&format!("{failed} .error-box")).role, "alert");
    assert_eq!(
        s.text(&format!("{failed} .error-box button")),
        "Reload the page"
    );
    s.assert_ax("button", "Reload the page");
    assert_eq!(
        s.text(&format!("{failed} .error-box a.btn")),
        "All lists",
        "the app's action sits in the error box"
    );
    let gone = st("not-found-actions");
    assert_eq!(s.text(&format!("{gone} .empty a.btn")), "All lists");
    // An error type without `Failure`, described by the app.
    let described = st("described");
    assert!(
        s.text(&format!("{described} .error-box"))
            .contains("could not be loaded")
    );
    assert_eq!(
        s.text(&format!("{described} .error-details li")),
        "HTTP 503"
    );
    assert!(s.exists(&format!("{described} .error-box button")));
    assert!(s.exists(&format!("{} .empty", st("described-not-found"))));
    // The action leads on.
    s.click(&format!("{failed} .error-box a.btn"));
    s.wait_until("location.pathname === '/flows/message-page'", 5_000);
    s.assert_clean();
}

#[test]
fn the_offline_note_retries_on_visible_and_on_a_timer() {
    let mut s = Session::new();
    s.open("/flows/offline-note", View::phone().lang("en"));
    // The page comes back to the front: the retry runs (online too); hidden: it does not.
    let visible = format!("{} [data-retries]", st("retry-on-visible"));
    assert_eq!(retries(&s, &visible), 0);
    let flip = |state: &str| -> bool {
        s.eval(&format!(
            "(() => {{ Object.defineProperty(document, 'visibilityState', \
             {{ configurable: true, get: () => {} }}); \
             document.dispatchEvent(new Event('visibilitychange', {{ bubbles: true }})); \
             return true; }})()",
            js_string(state)
        ))
    };
    assert!(flip("hidden"));
    s.sleep_ms(200);
    assert_eq!(
        retries(&s, &visible),
        0,
        "going to the back retries nothing"
    );
    assert!(flip("visible"));
    wait_data(&s, &visible, "retries", "1");
    // The other notes on the page (no retry_on_visible) stayed quiet.
    assert_eq!(retries(&s, &format!("{} [data-retries]", st("live"))), 0);

    // The timer: nothing while the server answers; every 300 ms while it does not.
    let timer = format!("{} [data-retries]", st("retry-timer"));
    let note = format!("{} .offline-note", st("retry-timer"));
    s.sleep_ms(800);
    assert_eq!(retries(&s, &timer), 0, "the server answers: no timer");
    s.click(&format!(
        "{} [data-action='unreachable']",
        st("retry-timer")
    ));
    s.wait_for(&format!("{note} button"), 3_000);
    s.wait_until(
        &format!(
            "Number(document.querySelector({}).dataset.retries) >= 2",
            js_string(&timer)
        ),
        3_000,
    );
    s.screenshot("offline-timer");
    // The server answers again: the note goes and the timer stops.
    s.click(&format!(
        "{} [data-action='unreachable']",
        st("retry-timer")
    ));
    s.wait_until(
        &format!(
            "!document.querySelector({})",
            js_string(&format!("{note} button"))
        ),
        3_000,
    );
    let stopped = retries(&s, &timer);
    s.sleep_ms(1_000);
    assert_eq!(retries(&s, &timer), stopped, "the timer stopped");
    s.assert_clean();
}

#[test]
fn settings_hide_a_section_take_import_options_and_tell_a_refused_download() {
    let mut s = Session::new();
    s.open("/flows/settings", View::phone().lang("en"));
    // A section the app hides: the attribute, out of the page and out of the tree.
    let hidden = st("section-hidden");
    let section = format!("{hidden} section.settings-section");
    assert!(s.exists(&format!(
        "{hidden} section.settings-section.gallery-section"
    )));
    assert_eq!(s.ax_of(&section).role, "region");
    s.click(&format!("{hidden} [data-action='hide-section']"));
    s.wait_until(
        &format!(
            "document.querySelector({}).hidden === true",
            js_string(&section)
        ),
        3_000,
    );
    let shown: bool = s.eval(&format!(
        "document.querySelector({}).getClientRects().length > 0",
        js_string(&section)
    ));
    assert!(!shown, "a hidden section takes no room");
    s.click(&format!("{hidden} [data-action='hide-section']"));
    s.wait_until(
        &format!(
            "document.querySelector({}).hidden === false",
            js_string(&section)
        ),
        3_000,
    );

    // The import's options sit between the line and the buttons, and the import reads them.
    let options = st("data-options");
    let order: Vec<String> = s.eval(&format!(
        "[...document.querySelector({}).children].map(e => e.tagName.toLowerCase() + '.' + e.className)",
        js_string(&format!("{options} section.settings-section"))
    ));
    assert_eq!(
        order,
        ["h2.", "p.", "fieldset.segmented", "div.btn-row"],
        "{order:?}"
    );
    s.assert_ax("group", "Import as");
    s.click(&format!("{options} .segmented-options button:nth-child(2)"));
    pick_file(
        &s,
        &format!("{options} input[type='file']"),
        "e30=",
        "backup.json",
        "application/json",
    );
    s.wait_for(&format!("{options} [data-log='import'] li"), 3_000);
    assert_eq!(
        s.text(&format!("{options} [data-log='import'] li")),
        "replace backup.json"
    );

    // A download the browser takes, then one it refuses (the object URL fails).
    let download = st("download");
    let result = format!("{download} [data-download]");
    s.click(&format!("{download} [data-action='download']"));
    wait_data(&s, &result, "download", "offered");
    let _: bool = s.eval(
        "(() => { URL.createObjectURL = () => { throw new Error('refused by the test'); }; \
         return true; })()",
    );
    s.click(&format!("{download} [data-action='download']"));
    wait_data(&s, &result, "download", "refused");
    assert_eq!(s.text(&result), "The browser refused the download.");
    s.screenshot("settings-download-refused");
    s.assert_clean();
}

#[test]
fn an_editor_with_its_own_save_asks_only_when_a_way_out_is_held() {
    let mut s = Session::new();
    s.open("/flows/editor", View::phone().lang("en"));
    let sec = st("own-save");
    let bar = format!("{sec} .discard-bar");
    let field = format!("{sec} input.input");
    // Changes, but the form has its own Save and Cancel: no bar.
    s.focus(&field);
    s.press("End");
    s.type_text(" changed");
    s.sleep_ms(300);
    assert!(!s.exists(&bar), "no bar while nothing is held back");
    // Leaving is held back, and now the bar asks.
    s.click(&format!("{sec} a[data-leave='own']"));
    s.wait_for(&format!("{bar} .discard-ask[role='alert']"), 3_000);
    assert_eq!(s.eval::<String>("location.pathname"), "/flows/editor");
    s.screenshot("editor-own-save-asks");
    // Its own Save saves, and the bar goes.
    s.click(&format!("{sec} [data-action='own-save']"));
    wait_data(
        &s,
        &format!("{sec} [data-own-saved]"),
        "own-saved",
        "Own buttons changed",
    );
    s.wait_until(
        &format!("!document.querySelector({})", js_string(&bar)),
        3_000,
    );
    // Its own Cancel: the changes go, nothing asks.
    s.focus(&field);
    s.type_text("x");
    s.click(&format!("{sec} [data-action='own-cancel']"));
    let value: String = s.eval(&format!(
        "document.querySelector({}).value",
        js_string(&field)
    ));
    assert_eq!(value, "Own buttons changed");
    s.sleep_ms(200);
    assert!(!s.exists(&bar));
    // Held back again, Discard follows the link.
    s.focus(&field);
    s.type_text("y");
    s.click(&format!("{sec} a[data-leave='own']"));
    s.wait_for(&format!("{bar} .discard-ask"), 3_000);
    s.click(&format!("{bar} button[type='button']"));
    s.wait_until("location.pathname === '/flows/debounce'", 5_000);
    s.assert_clean();
}

#[test]
fn the_image_picker_takes_photos_waits_while_busy_and_leaves_the_preview_to_the_app() {
    let mut s = Session::new();
    s.open("/flows/image-picker", View::phone().lang("en"));
    // The camera button: a second file input with capture, named by its label.
    let capture = st("capture");
    let camera = format!("{capture} input[capture='environment']");
    assert!(s.exists(&camera));
    assert_eq!(attr(&s, &camera, "accept"), "image/*");
    assert_eq!(s.count(&format!("{capture} label.file-btn")), 2);
    let named = s.ax_of(&camera);
    assert!(
        named.name.starts_with("Take a photo"),
        "the camera input is named by its label: {named:?}"
    );
    pick_file(&s, &camera, PNG, "photo.png", "image/png");
    s.wait_for(&format!("{capture} img.image-picker-preview"), 3_000);

    // Busy: the inputs and Remove are disabled and say so; a spinner stands in for the icon.
    let busy = st("busy");
    let input = format!("{busy} input[type='file']");
    assert_eq!(attr(&s, &input, "aria-busy"), "true");
    assert!(s.attr(&input, "disabled").is_some());
    assert!(s.exists(&format!("{busy} label.file-btn .spinner.small")));
    assert!(s.attr(&format!("{busy} .btn.ghost"), "disabled").is_some());
    s.click(&format!("{busy} [data-action='busy']"));
    s.wait_until(
        &format!(
            "!document.querySelector({}).hasAttribute('aria-busy')",
            js_string(&input)
        ),
        3_000,
    );
    assert!(s.attr(&input, "disabled").is_none());
    assert!(!s.exists(&format!("{busy} .spinner")));

    // No preview of its own: the file goes to the app at once, nothing is read; the app is busy
    // until its server's copy comes back as the value.
    let own = st("no-preview");
    let preview = format!("{own} img.image-picker-preview");
    let first = format!("{own} label.file-btn:first-of-type input");
    pick_file(&s, &first, &PNG[..40], "big-photo.png", "image/png");
    wait_data(&s, &format!("{own} [data-uploads]"), "uploads", "1");
    assert_eq!(
        attr(&s, &format!("{own} [data-file]"), "data-file"),
        "big-photo.png"
    );
    s.sleep_ms(150);
    assert!(!s.exists(&preview), "the picker read no preview of its own");
    assert_eq!(attr(&s, &first, "aria-busy"), "true");
    s.wait_for(&preview, 3_000);
    assert_eq!(
        attr(&s, &preview, "src"),
        format!("data:image/png;base64,{PNG}"),
        "the server's copy"
    );
    s.wait_until(
        &format!(
            "!document.querySelector({}).hasAttribute('aria-busy')",
            js_string(&first)
        ),
        3_000,
    );
    s.assert_clean();
}

/// Whether the document scrolls (more than one screen high).
fn document_scrolls(s: &Session) -> bool {
    s.eval("document.scrollingElement.scrollHeight > window.innerHeight + 1")
}

/// The computed `display` of the first element matching `selector`.
fn display(s: &Session, selector: &str) -> String {
    s.eval(&format!(
        "getComputedStyle(document.querySelector({})).display",
        js_string(selector)
    ))
}

#[test]
fn the_app_frame_in_full_screen_has_no_tab_bar_and_no_document_scroll() {
    let mut s = Session::new();
    s.open("/flows/app-frame-full-screen", View::phone().lang("en"));
    assert!(s.exists(".shell.full-screen"));
    assert_eq!(
        display(&s, ".shell > .nav"),
        "none",
        "no tab bar on a phone"
    );
    assert!(!document_scrolls(&s), "the document does not scroll");
    let main_scrolls: bool =
        s.eval("(() => { const m = document.querySelector('main'); return m.scrollHeight > m.clientHeight; })()");
    assert!(main_scrolls, "main scrolls by itself");
    let fills: bool = s.eval(
        "Math.abs(document.querySelector('.shell').getBoundingClientRect().height - window.innerHeight) < 1",
    );
    assert!(fills, "the shell is one screen high");
    // Scrolling to the composer moves main, not the page.
    let _: bool =
        s.eval("(() => { document.querySelector('#composer').scrollIntoView(); return true; })()");
    assert_eq!(s.eval::<f64>("window.scrollY"), 0.0);
    s.screenshot("full-screen-phone");
    // Off again: the tab bar and the page's own scroll come back.
    s.click("[data-action='full-screen']");
    s.wait_until("!document.querySelector('.shell.full-screen')", 3_000);
    assert_ne!(display(&s, ".shell > .nav"), "none");
    assert!(document_scrolls(&s));
    s.assert_clean();
    // On a wide screen the side navigation stays, and the document still does not scroll.
    s.open("/flows/app-frame-full-screen", View::desktop().lang("en"));
    assert_eq!(display(&s, ".shell > .nav"), "flex");
    assert!(!document_scrolls(&s));
    s.screenshot("full-screen-desktop");
    s.assert_clean();
}

#[test]
fn toasts_made_before_the_frame_show_in_its_area() {
    let mut s = Session::new();
    s.open("/flows/app-frame-toasts", View::phone().lang("en"));
    s.click("[data-action='sync']");
    wait_data(&s, "[data-action='sync']", "runs", "1");
    s.wait_for(".toasts .toast", 3_000);
    assert!(s.text(".toasts").contains("Synced."));
    assert_eq!(s.count(".toasts"), 1, "one area: the frame's");
    s.screenshot("toasts-made-before");
    s.assert_clean();
}

#[test]
fn the_maud_theme_section_posts_and_comes_back() {
    let mut s = Session::new();
    s.open_page("/maud/flows-settings", View::phone().lang("en"));
    let section = st("theme-section");
    s.assert_ax("region", "Theme");
    assert_eq!(
        attr(&s, &format!("{section} input[name='back']"), "value"),
        "/maud/flows-settings?lang=en"
    );
    let plum = format!("{section} button[name='palette'][value='plum']");
    let _: bool = s.eval(&format!(
        "(document.querySelector({}).scrollIntoView({{ block: 'center' }}), true)",
        js_string(&plum)
    ));
    s.click(&plum);
    s.wait_until(
        "document.documentElement.getAttribute('data-palette') === 'plum'",
        5_000,
    );
    assert_eq!(
        s.eval::<String>("location.pathname"),
        "/maud/flows-settings"
    );
    assert_eq!(attr(&s, &plum, "aria-pressed"), "true");
    assert!(
        s.cookies()
            .iter()
            .any(|(name, value)| name == "aba_theme" && value.contains("plum"))
    );
    s.assert_ax("region", "Sync");
    s.assert_clean();
}

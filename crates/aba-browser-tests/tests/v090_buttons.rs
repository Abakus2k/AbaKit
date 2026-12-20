//! 0.9.0: the buttons that open something, the icon-only link and the file picker, in headless
//! Chrome under the production CSP. The Leptos twin (`/widgets/buttons-v090`) and the maud twin
//! (`/maud/buttons-v090`): `aria-expanded` and `aria-haspopup` as the accessibility tree reads them
//! and as a click or a key changes them (Leptos), the icon link's name, tooltip, size and keys, the
//! file picker's keyboard reach, focus ring, `accept`, `capture`, busy state and the files it hands
//! to the app (Leptos), and the pages in every view.

use aba_browser_tests::{Session, View, js_string};

const EN: View = View::phone().lang("en");
const GALLERY: &str = "/widgets/buttons-v090";
const MAUD: &str = "/maud/buttons-v090";

fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

fn check_maud(s: &mut Session, path: &str) {
    for view in View::all() {
        s.open_page(path, view);
        s.assert_clean();
        s.assert_no_overflow();
        let page = path.trim_matches('/').replace('/', "-");
        s.screenshot(&format!("{page}-{}", view.slug()));
    }
}

/// `(width, height)` of the first element at `selector`.
fn size_of(s: &Session, selector: &str) -> (f64, f64) {
    let r: Vec<f64> = s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); return [r.width, r.height]; }})()",
        js_string(selector)
    ));
    (r[0], r[1])
}

fn style_of(s: &Session, selector: &str, property: &str) -> String {
    s.eval(&format!(
        "getComputedStyle(document.querySelector({})).getPropertyValue({})",
        js_string(selector),
        js_string(property)
    ))
}

// ---- the pages are clean ---------------------------------------------------------------------

#[test]
fn the_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page(GALLERY);
    check_maud(&mut s, MAUD);
}

// ---- a button that opens something -------------------------------------------------------------

#[test]
fn a_button_says_what_it_opens_and_whether_it_is_open() {
    for twin in [GALLERY, MAUD] {
        let mut s = Session::new();
        if twin == GALLERY {
            s.open(twin, EN);
        } else {
            s.open_page(twin, EN);
        }
        let state = "button-expanded";
        let add = at(state, "button:nth-child(1)");
        let options = at(state, "button:nth-child(2)");
        let filters = at(state, "button:nth-child(3)");
        assert_eq!(
            s.attr(&add, "aria-haspopup").as_deref(),
            Some("dialog"),
            "{twin}"
        );
        assert_eq!(
            s.attr(&add, "aria-expanded").as_deref(),
            Some("false"),
            "{twin}"
        );
        assert_eq!(
            s.attr(&options, "aria-haspopup").as_deref(),
            Some("menu"),
            "{twin}"
        );
        assert_eq!(
            s.attr(&options, "aria-expanded").as_deref(),
            Some("true"),
            "{twin}"
        );
        // A disclosure button has `aria-expanded` and no popup.
        assert_eq!(s.attr(&filters, "aria-haspopup"), None, "{twin}");
        assert_eq!(
            s.attr(&filters, "aria-expanded").as_deref(),
            Some("true"),
            "{twin}"
        );
        // What Chrome tells a screen reader.
        let node = s.ax_of(&add);
        assert_eq!(
            (node.role.as_str(), node.name.as_str()),
            ("button", "Add"),
            "{twin}"
        );
        assert_eq!(node.prop("expanded"), "false", "{twin}");
        assert_eq!(node.prop("hasPopup"), "dialog", "{twin}");
        let node = s.ax_of(&filters);
        assert_eq!(node.prop("expanded"), "true", "{twin}");
        assert_eq!(node.prop("hasPopup"), "", "{twin}");
        s.assert_clean();
    }
}

#[test]
fn a_button_that_shows_a_panel_follows_the_apps_state_by_click_and_keys() {
    let mut s = Session::new();
    s.open(GALLERY, EN);
    let button = at("button-toggle-panel", "button");
    let panel = at("button-toggle-panel", "[data-panel]");
    assert_eq!(s.attr(&button, "aria-expanded").as_deref(), Some("false"));
    assert_eq!(s.attr(&panel, "data-panel").as_deref(), Some("false"));
    s.click(&button);
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('aria-expanded') === 'true'",
            js_string(&button)
        ),
        2000,
    );
    assert_eq!(s.attr(&panel, "data-panel").as_deref(), Some("true"));
    assert_eq!(s.ax_of(&button).prop("expanded"), "true");
    // Space and Enter toggle it back, as for any button.
    s.focus(&button);
    s.press(" ");
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('aria-expanded') === 'false'",
            js_string(&button)
        ),
        2000,
    );
    s.press("Enter");
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('aria-expanded') === 'true'",
            js_string(&button)
        ),
        2000,
    );
    s.assert_clean();
}

#[test]
fn an_icon_button_that_opens_a_popup_keeps_its_name_and_tooltip() {
    let mut s = Session::new();
    s.open(GALLERY, EN);
    let button = at("icon-button-menu", "button");
    let node = s.ax_of(&button);
    assert_eq!(
        (node.role.as_str(), node.name.as_str()),
        ("button", "More actions")
    );
    assert_eq!(node.prop("hasPopup"), "menu");
    assert_eq!(node.prop("expanded"), "false");
    assert_eq!(s.attr(&button, "title").as_deref(), Some("More actions"));
    s.click(&button);
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.popup === 'true'",
            js_string(&at("icon-button-menu", "[data-popup]"))
        ),
        2000,
    );
    assert_eq!(s.ax_of(&button).prop("expanded"), "true");
    // 44 px to tap.
    let (w, h) = size_of(&s, &button);
    assert!(w >= 44.0 && h >= 44.0, "{w} x {h}");
    // The maud twin writes the same attributes.
    s.open_page(MAUD, EN);
    let twin = at("icon-button-menu", "button");
    assert_eq!(s.attr(&twin, "aria-haspopup").as_deref(), Some("menu"));
    assert_eq!(s.attr(&twin, "aria-expanded").as_deref(), Some("false"));
}

// ---- the icon link -----------------------------------------------------------------------------

#[test]
fn an_icon_link_is_a_named_44_px_link_that_goes_where_it_points() {
    for twin in [GALLERY, MAUD] {
        let mut s = Session::new();
        if twin == GALLERY {
            s.open(twin, EN);
        } else {
            s.open_page(twin, EN);
        }
        let back = at("icon-links", "a:nth-child(1)");
        let plus = at("icon-links", "a:nth-child(2)");
        for (selector, name) in [(&back, "All recipes"), (&plus, "New recipe")] {
            let node = s.ax_of(selector);
            assert_eq!(
                (node.role.as_str(), node.name.as_str()),
                ("link", name),
                "{twin}"
            );
            assert_eq!(s.attr(selector, "title").as_deref(), Some(name), "{twin}");
            assert!(s.attr(selector, "href").is_some(), "{twin}");
            let (w, h) = size_of(&s, selector);
            assert!(w >= 44.0 && h >= 44.0, "{twin}: {w} x {h}");
            // Looks like the icon button: no underline, round, the muted colour.
            assert_eq!(
                style_of(&s, selector, "text-decoration-line"),
                "none",
                "{twin}"
            );
            assert_eq!(style_of(&s, selector, "border-radius"), "50%", "{twin}");
        }
        // The keyboard reaches it and Enter follows it.
        s.focus(&plus);
        s.press("Enter");
        s.wait_until("location.hash === '#new'", 2000);
        s.assert_clean();
    }
}

#[test]
fn an_icon_link_runs_the_apps_click_before_it_goes() {
    let mut s = Session::new();
    s.open(GALLERY, EN);
    let counter = at("icon-links", "[data-link-clicks]");
    assert_eq!(s.attr(&counter, "data-link-clicks").as_deref(), Some("0"));
    s.click(&at("icon-links", "a:nth-child(1)"));
    s.wait_until("location.hash === '#back'", 2000);
    assert_eq!(s.attr(&counter, "data-link-clicks").as_deref(), Some("1"));
}

// ---- the file picker ---------------------------------------------------------------------------

/// Puts `(name, bytes-as-text)` files into the input at `selector` as a person picking them does,
/// and fires `change`.
fn pick(s: &Session, selector: &str, files: &[(&str, &str)]) {
    let list: Vec<serde_json::Value> = files
        .iter()
        .map(|(name, body)| serde_json::json!([name, body]))
        .collect();
    let ok: bool = s.eval(&format!(
        "(() => {{
            const input = document.querySelector({sel});
            const dt = new DataTransfer();
            for (const [name, body] of {files}) {{ dt.items.add(new File([body], name)); }}
            input.files = dt.files;
            input.dispatchEvent(new Event('change', {{ bubbles: true }}));
            return true;
        }})()",
        sel = js_string(selector),
        files = serde_json::Value::Array(list),
    ));
    assert!(ok);
}

fn lines(s: &Session, name: &str) -> Vec<String> {
    s.eval(&format!(
        "[...document.querySelectorAll({})].map(li => li.textContent)",
        js_string(&at("file-pickers", &format!("[data-log='{name}'] li")))
    ))
}

#[test]
fn a_file_picker_is_reached_by_tab_shows_its_focus_on_the_label_and_hands_over_the_files() {
    let mut s = Session::new();
    s.open(GALLERY, EN);
    let audio = at("file-pickers", "label:nth-child(1)");
    let audio_input = format!("{audio} input");
    // Named by its text, a button-looking label around a hidden input.
    assert_eq!(s.attr(&audio_input, "accept").as_deref(), Some("audio/*"));
    assert_eq!(s.attr(&audio_input, "capture"), None);
    assert_eq!(s.ax_of(&audio_input).name, "Choose an audio file");
    let (w, h) = size_of(&s, &audio);
    assert!(w >= 44.0 && h >= 44.0, "{w} x {h}");
    // Tab from the link before it reaches the input, and the ring is drawn on the label.
    s.focus(&at("icon-links", "a:nth-child(2)"));
    s.press("Tab");
    let focused = s.focused();
    assert_eq!(focused.tag, "input", "{focused:?}");
    assert_eq!(style_of(&s, &audio, "outline-style"), "solid");
    assert_eq!(style_of(&s, &audio, "outline-width"), "3px");
    // Files reach the app as they are, in order, once per pick; the same file twice fires twice.
    pick(&s, &audio_input, &[("clip.mp3", "abc")]);
    pick(&s, &audio_input, &[("clip.mp3", "abc")]);
    s.wait_until(
        &format!(
            "document.querySelectorAll({}).length === 2",
            js_string(&at("file-pickers", "[data-log='audio'] li"))
        ),
        3000,
    );
    assert_eq!(lines(&s, "audio"), vec!["clip.mp3 3", "clip.mp3 3"]);
    // Several files at once for the one that allows it.
    let photos = at("file-pickers", "label:nth-child(2) input");
    assert_eq!(s.attr(&photos, "capture").as_deref(), Some("environment"));
    assert!(s.attr(&photos, "multiple").is_some());
    pick(&s, &photos, &[("a.jpg", "12"), ("b.jpg", "345")]);
    s.wait_until(
        &format!(
            "document.querySelectorAll({}).length === 1",
            js_string(&at("file-pickers", "[data-log='photos'] li"))
        ),
        3000,
    );
    assert_eq!(lines(&s, "photos"), vec!["a.jpg 2, b.jpg 3"]);
    s.assert_clean();
}

#[test]
fn a_busy_file_picker_is_disabled_and_looks_it() {
    let mut s = Session::new();
    s.open(GALLERY, EN);
    let audio = at("file-pickers", "label:nth-child(1)");
    let input = format!("{audio} input");
    assert_eq!(s.attr(&input, "disabled"), None);
    s.click(&at("file-pickers", "button"));
    s.wait_until(
        &format!("document.querySelector({}).disabled", js_string(&input)),
        2000,
    );
    assert_eq!(s.attr(&input, "aria-busy").as_deref(), Some("true"));
    assert_eq!(style_of(&s, &audio, "opacity"), "0.55");
    assert_eq!(style_of(&s, &audio, "cursor"), "not-allowed");
    assert!(s.ax_of(&input).prop("disabled") == "true");
}

#[test]
fn a_picker_without_a_text_speaks_the_pages_language() {
    let mut s = Session::new();
    s.open(GALLERY, View::phone().lang("de"));
    assert_eq!(
        s.text(&at("file-picker-default", "label span")),
        "Datei auswählen"
    );
    s.open(GALLERY, View::phone().lang("en"));
    assert_eq!(
        s.text(&at("file-picker-default", "label span")),
        "Choose a file"
    );
    // No `accept`, no `capture`, no `multiple` when the app sets none.
    let input = at("file-picker-default", "input");
    assert_eq!(s.attr(&input, "accept"), None);
    assert_eq!(s.attr(&input, "capture"), None);
    assert_eq!(s.attr(&input, "multiple"), None);
}

#[test]
fn the_maud_file_picker_is_the_same_label_button() {
    let mut s = Session::new();
    s.open_page(MAUD, EN);
    let audio = at("file-pickers", "label:nth-child(1)");
    assert_eq!(
        s.ax_of(&format!("{audio} input")).name,
        "Choose an audio file"
    );
    assert_eq!(
        s.attr(&format!("{audio} input"), "name").as_deref(),
        Some("clip")
    );
    assert_eq!(
        s.attr(&at("file-pickers", "label:nth-child(2) input"), "capture")
            .as_deref(),
        Some("environment")
    );
    let busy = at("file-pickers", "label:nth-child(3) input");
    assert!(s.attr(&busy, "disabled").is_some());
    assert_eq!(
        style_of(&s, &at("file-pickers", "label:nth-child(3)"), "opacity"),
        "0.55"
    );
    s.focus(&format!("{audio} input"));
    s.press("Shift+Tab");
    s.press("Tab");
    assert_eq!(style_of(&s, &audio, "outline-width"), "3px");
    s.assert_clean();
}

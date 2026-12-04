//! Owner: W3 (flows). Browser tests of the flows (gallery area `/flows/...`): every page in every
//! view, the app frame's title, lang and focus after a navigation, both confirmations of delete
//! everything, the unsaved-changes guard, retry, the offline note, the shortcuts, the image
//! picker, Markdown and the debounce.
//!
//! Run: see docs/conventions.md, "Browser tests" (one Chrome per `Session`, at most
//! `ABA_BROWSERS` at once).

use aba_browser_tests::{Session, View, js_string};
// Deprecated in the protocol for a rule-based form, still the way to go offline in Chrome.
#[allow(deprecated)]
use chromiumoxide::cdp::browser_protocol::network::EmulateNetworkConditionsParams;

/// Every page of the flows area.
const PAGES: [&str; 12] = [
    "app-frame",
    "app-frame-own-title",
    "settings",
    "confirm-inline",
    "editor",
    "load-view",
    "message-page",
    "offline-note",
    "shortcuts",
    "image-picker",
    "markdown",
    "debounce",
];

/// A 1 x 1 px PNG, base64.
const PNG: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";

/// The section of a state on the open page.
fn st(name: &str) -> String {
    format!("[data-state='{name}']")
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

/// Base64 of a text.
fn b64(text: &str) -> String {
    const ABC: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes = text.as_bytes();
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ABC[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// An attribute that must be there.
fn attr(s: &Session, selector: &str, name: &str) -> String {
    s.attr(selector, name)
        .unwrap_or_else(|| panic!("{selector} has no {name}"))
}

#[test]
fn every_flow_page_is_clean_in_every_view() {
    let mut s = Session::new();
    for page in PAGES {
        let path = format!("/flows/{page}");
        s.check_page(&path);
        // And in English, on a small phone.
        s.open(&path, View::small_phone().lang("en"));
        s.assert_clean();
        s.assert_no_overflow();
    }
}

#[test]
fn the_app_frame_keeps_title_lang_and_focus() {
    let mut s = Session::new();
    s.open("/flows/app-frame", View::phone().lang("en"));
    s.assert_clean();
    assert_eq!(s.eval::<String>("document.title"), "Start · Gallery app");
    assert_eq!(s.attr("html", "lang").as_deref(), Some("en"));
    assert_eq!(
        attr(&s, ".nav-link[aria-current='page']", "href"),
        "/flows/app-frame?tab=start"
    );
    s.assert_ax("main", "");
    // A navigation: the title follows, the focus goes to main.
    s.click(".nav-link[href='/flows/app-frame?tab=lists']");
    s.wait_until("document.title === 'Lists · Gallery app'", 5_000);
    s.wait_until(
        "document.activeElement && document.activeElement.id === 'main'",
        5_000,
    );
    assert_eq!(
        attr(&s, ".nav-link[aria-current='page']", "href"),
        "/flows/app-frame?tab=lists"
    );
    assert_eq!(s.text("main h1"), "Lists");
    // The toasts are the frame's.
    s.click("[data-action='toast']");
    s.wait_for(".toasts .toast", 3_000);
    assert!(s.text(".toasts").contains("Saved."));
    s.screenshot("app-frame-lists-toast");
    s.assert_clean();
    // German: the title and the page's language follow.
    s.open("/flows/app-frame", View::desktop().lang("de"));
    assert_eq!(s.eval::<String>("document.title"), "Start · Galerie-App");
    assert_eq!(s.attr("html", "lang").as_deref(), Some("de"));
    s.click(".nav-link[href='/flows/app-frame?tab=settings']");
    s.wait_until("document.title === 'Einstellungen · Galerie-App'", 5_000);
    s.wait_until("document.activeElement.id === 'main'", 5_000);
    s.assert_clean();
}

#[test]
fn delete_everything_needs_both_confirmations() {
    let mut s = Session::new();
    s.open("/flows/settings", View::phone().lang("en"));
    let sec = st("delete-everything");
    let entries = format!("{sec} [data-entries]");
    let start = format!("{sec} .danger-zone > .btn-row .btn.danger");
    let notice = format!("{sec} .notice[role='alert']");
    let dialog = format!("{sec} dialog.sheet");
    let open_dialog = format!("{sec} dialog.sheet[open]");
    let word = format!("{open_dialog} input.input");
    let submit = format!("{open_dialog} button[type='submit']");
    let log = |s: &Session| -> Vec<String> {
        s.eval(&format!(
            "[...document.querySelectorAll({})].map(li => li.textContent.trim())",
            js_string(&format!("{sec} [data-log='delete'] li"))
        ))
    };
    s.assert_ax("region", "Delete everything");
    assert!(
        s.exists(&dialog),
        "the second confirmation's sheet is there, closed"
    );

    // 1. The first confirmation, cancelled with the keyboard: nothing deleted.
    s.click(&start);
    s.wait_for(&notice, 3_000);
    assert!(s.text(&notice).contains("Really delete everything?"));
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Cancel'",
        3_000,
    );
    s.screenshot("delete-first-confirmation");
    s.press("Enter");
    s.wait_until(
        &format!("!document.querySelector({})", js_string(&notice)),
        3_000,
    );
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Delete everything'",
        3_000,
    );
    assert_eq!(attr(&s, &entries, "data-entries"), "3");

    // 2. Continue opens the second confirmation; Escape cancels it: nothing deleted.
    s.click(&start);
    s.wait_for(&notice, 3_000);
    s.click(&format!("{notice} .btn.danger"));
    s.wait_for(&open_dialog, 3_000);
    s.wait_until("document.activeElement.tagName === 'INPUT'", 3_000);
    assert_eq!(s.attr(&submit, "disabled").as_deref(), Some(""));
    assert!(s.text(&open_dialog).contains("Type DELETE"));
    s.type_text("DELET");
    assert_eq!(
        s.attr(&submit, "disabled").as_deref(),
        Some(""),
        "a word that is not quite it"
    );
    s.screenshot("delete-second-confirmation");
    s.press("Escape");
    s.wait_until(
        &format!("!document.querySelector({})", js_string(&open_dialog)),
        3_000,
    );
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Delete everything'",
        3_000,
    );
    assert_eq!(attr(&s, &entries, "data-entries"), "3");
    assert!(log(&s).is_empty());

    // 3. The sheet's Cancel, and the back gesture: nothing deleted.
    s.click(&start);
    s.click(&format!("{notice} .btn.danger"));
    s.wait_for(&open_dialog, 3_000);
    s.click(&format!("{open_dialog} .btn-row button[type='button']"));
    s.wait_until(
        &format!("!document.querySelector({})", js_string(&open_dialog)),
        3_000,
    );
    s.click(&start);
    s.click(&format!("{notice} .btn.danger"));
    s.wait_for(&open_dialog, 3_000);
    s.sleep_ms(100);
    s.eval::<serde_json::Value>("history.back()");
    s.wait_until(
        &format!("!document.querySelector({})", js_string(&open_dialog)),
        3_000,
    );
    assert_eq!(attr(&s, &entries, "data-entries"), "3");
    assert!(log(&s).is_empty());

    // 4. Both confirmations and the word (any case): the safety copy, then the wipe.
    s.click(&start);
    s.click(&format!("{notice} .btn.danger"));
    s.wait_for(&open_dialog, 3_000);
    s.wait_until("document.activeElement.tagName === 'INPUT'", 3_000);
    s.type_text("delete");
    assert_eq!(s.attr(&submit, "disabled"), None);
    s.press("Enter");
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.entries === '0'",
            js_string(&entries)
        ),
        3_000,
    );
    assert_eq!(log(&s), ["safety copy", "wiped"]);
    s.wait_until(
        &format!("!document.querySelector({})", js_string(&open_dialog)),
        3_000,
    );
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Delete everything'",
        3_000,
    );

    // 5. Without the safety copy ticked: only the wipe.
    s.click(&format!("{sec} [data-action='refill']"));
    s.click(&format!("{sec} .check-line input"));
    assert!(!s.eval::<bool>(&format!(
        "document.querySelector({}).checked",
        js_string(&format!("{sec} .check-line input"))
    )));
    s.click(&start);
    s.click(&format!("{notice} .btn.danger"));
    s.wait_for(&word, 3_000);
    s.focus(&word);
    s.type_text("DELETE");
    s.click(&submit);
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.entries === '0'",
            js_string(&entries)
        ),
        3_000,
    );
    assert_eq!(log(&s), ["wiped"]);
    s.assert_clean();

    // German: the word to type is the German one.
    s.open("/flows/settings", View::phone().lang("de"));
    s.click(&start);
    s.wait_for(&notice, 3_000);
    s.click(&format!("{notice} .btn.danger"));
    s.wait_for(&open_dialog, 3_000);
    assert!(s.text(&open_dialog).contains("LÖSCHEN"));
    s.focus(&word);
    s.type_text("DELETE");
    assert_eq!(s.attr(&submit, "disabled").as_deref(), Some(""));
    s.press("Escape");
    s.assert_clean();
}

#[test]
fn a_failed_safety_copy_stops_the_wipe() {
    let mut s = Session::new();
    s.open("/flows/settings", View::phone().lang("en"));
    let sec = st("delete-everything-copy-fails");
    let open_dialog = format!("{sec} dialog.sheet[open]");
    s.click(&format!("{sec} .danger-zone > .btn-row .btn.danger"));
    s.click(&format!("{sec} .notice .btn.danger"));
    s.wait_for(&open_dialog, 3_000);
    s.focus(&format!("{open_dialog} input.input"));
    s.type_text("DELETE");
    s.press("Enter");
    s.wait_for(&format!("{open_dialog} .field-error[role='alert']"), 3_000);
    assert!(
        s.text(&format!("{open_dialog} .field-error"))
            .contains("the disk is full")
    );
    assert_eq!(
        attr(&s, &format!("{sec} [data-entries]"), "data-entries"),
        "3"
    );
    s.screenshot("delete-copy-failed");
    s.assert_clean();
}

#[test]
fn cancelling_while_the_safety_copy_runs_keeps_the_data() {
    let mut s = Session::new();
    s.open("/flows/settings", View::phone().lang("en"));
    let sec = st("delete-everything-slow-copy");
    let entries = format!("{sec} [data-entries]");
    let start = format!("{sec} .danger-zone > .btn-row .btn.danger");
    let notice = format!("{sec} .notice[role='alert']");
    let open_dialog = format!("{sec} dialog.sheet[open]");
    let word = format!("{open_dialog} input.input");
    let submit = format!("{open_dialog} button[type='submit']");
    let log_items = js_string(&format!("{sec} [data-log='delete'] li"));
    let log = |s: &Session| -> Vec<String> {
        s.eval(&format!(
            "[...document.querySelectorAll({log_items})].map(li => li.textContent.trim())"
        ))
    };
    let log_len = |n: usize| format!("document.querySelectorAll({log_items}).length === {n}");
    let closed = format!("!document.querySelector({})", js_string(&open_dialog));
    // Both confirmations and the word; the safety copy (a second) starts, the `n`th time.
    let confirm = |s: &Session, n: usize| {
        s.click(&start);
        s.wait_for(&notice, 3_000);
        s.click(&format!("{notice} .btn.danger"));
        s.wait_for(&word, 3_000);
        s.focus(&word);
        s.type_text("DELETE");
        s.press("Enter");
        s.wait_until(
            &format!(
                "[...document.querySelectorAll({log_items})]\
                 .filter(li => li.textContent.trim() === 'copy started').length === {n}"
            ),
            3_000,
        );
        assert_eq!(s.attr(&submit, "aria-busy").as_deref(), Some("true"));
    };

    // 1. Escape while the copy runs: the sheet closes, the copy ends, nothing is deleted.
    confirm(&s, 1);
    s.press("Escape");
    s.wait_until(&closed, 3_000);
    s.wait_until(&log_len(2), 3_000);
    s.sleep_ms(300);
    assert_eq!(log(&s), ["copy started", "safety copy"]);
    assert_eq!(attr(&s, &entries, "data-entries"), "3");
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Delete everything'",
        3_000,
    );

    // 2. The sheet's Cancel while the copy runs: the same.
    confirm(&s, 2);
    s.screenshot("delete-safety-copy-running");
    s.click(&format!("{open_dialog} .btn-row button[type='button']"));
    s.wait_until(&closed, 3_000);
    s.wait_until(&log_len(4), 3_000);
    s.sleep_ms(300);
    assert!(!log(&s).iter().any(|l| l == "wiped"), "{:?}", log(&s));
    assert_eq!(attr(&s, &entries, "data-entries"), "3");
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Delete everything'",
        3_000,
    );

    // 3. Cancelled and asked again at once: the first copy's end does not wipe, the second
    // run's does, once.
    confirm(&s, 3);
    s.press("Escape");
    s.wait_until(&closed, 3_000);
    // The danger button is drawn anew and gets the focus (a few ms, well inside the copy's second).
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Delete everything'",
        3_000,
    );
    confirm(&s, 4);
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.entries === '0'",
            js_string(&entries)
        ),
        5_000,
    );
    s.wait_until(&log_len(9), 3_000);
    s.sleep_ms(300);
    let lines = log(&s);
    assert_eq!(
        lines.iter().filter(|l| *l == "wiped").count(),
        1,
        "{lines:?}"
    );
    assert_eq!(lines.last().map(String::as_str), Some("wiped"), "{lines:?}");
    s.wait_until(&closed, 3_000);
    s.assert_clean();
}

#[test]
fn settings_data_language_and_about() {
    let mut s = Session::new();
    s.open("/flows/settings", View::phone().lang("en"));
    for region in ["Language", "Data", "About", "Delete everything"] {
        s.assert_ax("region", region);
    }
    // Export: the app's file as a download (caught here instead of saved).
    let _: bool = s.eval(
        "(() => { window.__downloads = []; HTMLAnchorElement.prototype.click = function () { \
         window.__downloads.push([this.download, this.href.slice(0, 5)]); }; return true; })()",
    );
    s.click(&format!("{} .btn-row button", st("data")));
    s.wait_until("window.__downloads.length === 1", 3_000);
    let download: Vec<String> = s.eval("window.__downloads[0]");
    assert_eq!(download, ["gallery-export.json", "blob:"]);
    // Import: the picked file's name and text reach the app.
    pick_file(
        &s,
        &format!("{} input[type='file']", st("data")),
        &b64("{\"entries\":[]}"),
        "backup.json",
        "application/json",
    );
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.includes('import backup.json 14')",
            js_string(&format!("{} [data-log='data']", st("data")))
        ),
        3_000,
    );
    // Language: a tap sets the app's language.
    let lang = format!("{} [data-chosen]", st("language"));
    assert_eq!(attr(&s, &lang, "data-chosen"), "en");
    s.click(&format!("{} .segmented-options button", st("language")));
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.chosen === 'de'",
            js_string(&lang)
        ),
        3_000,
    );
    assert_eq!(
        s.attr(
            &format!("{} .segmented-options button", st("language")),
            "aria-pressed"
        )
        .as_deref(),
        Some("true")
    );
    // About: the version.
    assert_eq!(
        s.text(&format!("{} dd", st("about"))),
        env!("CARGO_PKG_VERSION")
    );
    s.assert_clean();
}

#[test]
fn confirm_inline_asks_in_place() {
    let mut s = Session::new();
    s.open("/flows/confirm-inline", View::phone().lang("en"));
    let sec = st("idle");
    let count = format!("{sec} [data-count]");
    let inline = format!("{sec} .confirm-inline");
    let armed = format!("{sec} .confirm-inline.armed");
    // The first tap asks; the focus goes to Cancel; Escape goes back.
    s.click(&format!("{inline} button"));
    s.wait_for(&armed, 3_000);
    let group = s.ax_of(&armed);
    assert_eq!(
        (group.role.as_str(), group.name.as_str()),
        ("group", "Delete")
    );
    assert!(s.text(&armed).starts_with("Sure?"));
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Cancel'",
        3_000,
    );
    s.press("Escape");
    s.wait_until(
        &format!("!document.querySelector({})", js_string(&armed)),
        3_000,
    );
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Delete'",
        3_000,
    );
    assert_eq!(attr(&s, &count, "data-count"), "0");
    // With the keyboard: Enter asks, Shift+Tab reaches the action, Enter runs it once.
    s.press("Enter");
    s.wait_for(&armed, 3_000);
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Cancel'",
        3_000,
    );
    s.press("Shift+Tab");
    assert_eq!(s.focused().class, "btn danger");
    s.press("Enter");
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.count === '1'",
            js_string(&count)
        ),
        3_000,
    );
    s.wait_until(
        &format!("!document.querySelector({})", js_string(&armed)),
        3_000,
    );
    // Cancel with a tap.
    s.click(&format!("{inline} button"));
    s.wait_for(&armed, 3_000);
    s.click(&format!("{armed} button:last-child"));
    s.wait_until(
        &format!("!document.querySelector({})", js_string(&armed)),
        3_000,
    );
    assert_eq!(attr(&s, &count, "data-count"), "1");
    // Unanswered, it never goes while the focus is in it (its buttons never vanish under a
    // keyboard), and goes back by itself 6 s after the focus left it.
    s.click(&format!("{inline} button"));
    s.wait_for(&armed, 3_000);
    s.wait_until(
        "document.activeElement.textContent.trim() === 'Cancel'",
        3_000,
    );
    s.sleep_ms(4_000);
    s.press("Shift+Tab");
    assert_eq!(s.focused().class, "btn danger");
    s.sleep_ms(3_000);
    assert!(s.exists(&armed), "it went while the focus was in it");
    assert_eq!(s.focused().class, "btn danger");
    let _: bool = s.eval("(document.activeElement.blur(), true)");
    s.sleep_ms(5_000);
    assert!(s.exists(&armed), "still asking 5 s after the focus left");
    s.wait_until(
        &format!("!document.querySelector({})", js_string(&armed)),
        3_000,
    );
    assert_eq!(attr(&s, &count, "data-count"), "1");
    // In a list: the second tap removes the row.
    let rows = format!("{} [data-rows]", st("in-a-list"));
    s.click(&format!(
        "{} [data-row='2'] .confirm-inline button",
        st("in-a-list")
    ));
    s.click(&format!(
        "{} [data-row='2'] .confirm-inline .btn.danger",
        st("in-a-list")
    ));
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.rows === '2'",
            js_string(&rows)
        ),
        3_000,
    );
    assert!(!s.exists(&format!("{} [data-row='2']", st("in-a-list"))));
    s.assert_clean();
}

#[test]
fn the_editor_guards_unsaved_changes() {
    let mut s = Session::new();
    s.open("/flows/editor", View::phone().lang("en"));
    let sec = st("editor");
    let bar = format!("{sec} .discard-bar");
    let field = format!("{sec} input.input");
    let unload_prevented = "(() => { const e = new Event('beforeunload', { cancelable: true }); \
                            window.dispatchEvent(e); return e.defaultPrevented; })()";
    assert!(!s.exists(&bar), "a clean form has no bar");
    assert!(!s.eval::<bool>(unload_prevented));
    // A change shows the bar.
    s.focus(&field);
    s.press("End");
    s.type_text(" more");
    s.wait_for(&bar, 3_000);
    let region = s.ax_of(&bar);
    assert_eq!(
        (region.role.as_str(), region.name.as_str()),
        ("region", "Unsaved changes")
    );
    // Closing the tab asks (the browser's own question).
    assert!(s.eval::<bool>(unload_prevented));
    // A link is held back and the bar asks.
    s.click(&format!("{sec} a[data-leave]"));
    s.wait_for(&format!("{bar} .discard-ask[role='alert']"), 3_000);
    assert_eq!(s.eval::<String>("location.pathname"), "/flows/editor");
    s.screenshot("editor-asks");
    // Discard: the changes go and the link is followed.
    s.click(&format!("{bar} button[type='button']"));
    s.wait_until("location.pathname === '/flows/markdown'", 5_000);
    s.assert_clean();

    // Save: Enter in a field submits; the bar goes; nothing is held any more.
    s.open("/flows/editor", View::phone().lang("en"));
    s.focus(&field);
    s.press("End");
    s.type_text(" two");
    s.wait_for(&bar, 3_000);
    s.press("Enter");
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.saved === 'A first note two'",
            js_string(&format!("{sec} [data-saved]"))
        ),
        3_000,
    );
    s.wait_until(
        &format!("!document.querySelector({})", js_string(&bar)),
        3_000,
    );
    assert!(!s.eval::<bool>(unload_prevented));
    // Discard without a held way out: back to the saved text.
    s.focus(&field);
    s.type_text("x");
    s.wait_for(&bar, 3_000);
    s.click(&format!("{bar} button[type='button']"));
    s.wait_until(
        &format!("!document.querySelector({})", js_string(&bar)),
        3_000,
    );
    let value: String = s.eval(&format!(
        "document.querySelector({}).value",
        js_string(&field)
    ));
    assert_eq!(value, "A first note two");
    s.assert_clean();
}

#[test]
fn an_editor_in_a_sheet_holds_the_back_gesture() {
    let mut s = Session::new();
    s.open("/flows/editor", View::phone().lang("en"));
    let sec = st("in-a-sheet");
    let open_dialog = format!("{sec} dialog.sheet[open]");
    s.click(&format!("{sec} [data-action='open-sheet']"));
    s.wait_for(&open_dialog, 3_000);
    s.focus(&format!("{open_dialog} input.input"));
    s.press("End");
    s.type_text(" changed");
    s.wait_for(&format!("{open_dialog} .discard-bar"), 3_000);
    // Back and Escape keep the sheet open and the bar asks.
    s.sleep_ms(100);
    s.eval::<serde_json::Value>("history.back()");
    s.wait_for(&format!("{open_dialog} .discard-ask"), 3_000);
    s.sleep_ms(300);
    assert!(s.exists(&open_dialog), "the back gesture was held");
    s.press("Escape");
    s.sleep_ms(300);
    assert!(s.exists(&open_dialog), "Escape was held");
    s.screenshot("sheet-editor-asks");
    // Discard: the changes go, and the next way out closes the sheet.
    s.click(&format!("{open_dialog} .discard-bar button[type='button']"));
    s.wait_until(
        &format!(
            "!document.querySelector({})",
            js_string(&format!("{open_dialog} .discard-bar"))
        ),
        3_000,
    );
    s.eval::<serde_json::Value>("history.back()");
    s.wait_until(
        &format!("!document.querySelector({})", js_string(&open_dialog)),
        3_000,
    );
    assert_eq!(
        attr(&s, &format!("{sec} [data-sheet-saved]"), "data-sheet-saved"),
        "In a sheet"
    );
    s.assert_clean();
}

#[test]
fn the_load_view_retries() {
    let mut s = Session::new();
    s.open("/flows/load-view", View::phone().lang("en"));
    // Loading is a status (its words are its content), a failure an alert.
    let loading = format!("{} .loading", st("loading"));
    assert_eq!(s.ax_of(&loading).role, "status");
    assert_eq!(s.text(&loading), "Loading …");
    assert_eq!(
        s.ax_of(&format!("{} .error-box", st("failed"))).role,
        "alert"
    );
    s.assert_ax("button", "Try again");
    let live = st("live");
    s.click(&format!("{live} [data-action='load']"));
    s.wait_for(&format!("{live} .loading[role='status']"), 3_000);
    s.wait_for(&format!("{live} .error-box[role='alert']"), 3_000);
    assert!(
        s.text(&format!("{live} .error-box"))
            .contains("could not be loaded")
    );
    s.click(&format!("{live} .error-box button"));
    s.wait_for(&format!("{live} [data-ready]"), 3_000);
    assert_eq!(
        s.text(&format!("{live} [data-ready]")),
        "Three entries are here."
    );
    assert_eq!(attr(&s, &format!("{live} [data-tries]"), "data-tries"), "2");
    assert!(s.text(&st("not-found")).contains("Not found"));
    s.assert_clean();
}

#[test]
#[allow(deprecated)]
fn the_offline_note_follows_the_connection() {
    let mut s = Session::new();
    s.open("/flows/offline-note", View::phone().lang("en"));
    let live = st("live");
    let note = format!("{live} .offline-note");
    let retries = format!("{live} [data-retries]");
    assert!(!s.exists(&format!("{note} button")), "online: no note");
    let region = s.ax_of(&note);
    assert_eq!(region.role, "status", "the status region stays in the page");
    // The device goes offline.
    s.block_on(
        s.page()
            .execute(EmulateNetworkConditionsParams::new(true, 0.0, -1.0, -1.0)),
    )
    .expect("offline");
    s.wait_until("navigator.onLine === false", 3_000);
    s.wait_for(&format!("{note} button"), 3_000);
    assert!(s.text(&note).starts_with("Offline."));
    s.screenshot("offline");
    // "Try now" runs the retry.
    s.click(&format!("{note} button"));
    assert_eq!(attr(&s, &retries, "data-retries"), "1");
    // Back online: the note goes and the retry runs once by itself.
    s.block_on(
        s.page()
            .execute(EmulateNetworkConditionsParams::new(false, 0.0, -1.0, -1.0)),
    )
    .expect("online");
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.retries === '2'",
            js_string(&retries)
        ),
        3_000,
    );
    s.wait_until(
        &format!(
            "!document.querySelector({})",
            js_string(&format!("{note} button"))
        ),
        3_000,
    );
    s.sleep_ms(300);
    assert_eq!(attr(&s, &retries, "data-retries"), "2");
    s.assert_clean();
}

#[test]
fn shortcuts_follow_the_rules() {
    let mut s = Session::new();
    s.open("/flows/shortcuts", View::desktop().lang("en"));
    let live = format!("{} [data-count]", st("live"));
    let read = |s: &Session, name: &str| -> String {
        s.attr(&live, &format!("data-{name}")).unwrap_or_default()
    };
    // The keys on the page.
    s.press("n");
    s.press("N");
    assert_eq!(read(&s, "count"), "2", "a letter in both cases");
    s.press("2");
    assert_eq!(read(&s, "picked"), "1", "the second digit is index 1");
    s.press("Control+n");
    s.press("Alt+n");
    assert_eq!(read(&s, "count"), "2", "never with Ctrl or Alt");
    s.press("?");
    s.wait_for(&format!("{} dl.shortcuts", st("live")), 3_000);
    // Never while typing in a field.
    s.focus("#shortcut-field");
    s.press("n");
    s.press("3");
    assert_eq!(read(&s, "count"), "2");
    assert_eq!(read(&s, "picked"), "1");
    let typed: String = s.eval("document.querySelector('#shortcut-field').value");
    assert_eq!(typed, "n3");
    // Enter on a button the keyboard reached is the button's own.
    s.press("Tab");
    assert_eq!(s.focused().text, "A button");
    s.press("Enter");
    assert_eq!(read(&s, "presses"), "1");
    assert_eq!(read(&s, "went"), "0");
    // After a click the focus it keeps does not count: Enter and Space go on, and the Space's
    // keyup does not press the button as well.
    s.click("[data-action='press']");
    assert_eq!(read(&s, "presses"), "2");
    s.press("Enter");
    s.press(" ");
    assert_eq!(read(&s, "went"), "2");
    assert_eq!(read(&s, "presses"), "2");
    // Never while a sheet (a modal dialog) is open.
    let _: bool = s.eval(
        "(() => { const d = document.createElement('dialog'); d.id = 'probe'; \
         d.append(document.createElement('button')); document.body.append(d); d.showModal(); \
         return true; })()",
    );
    s.press("n");
    assert_eq!(read(&s, "count"), "2");
    let _: bool = s.eval("(() => { document.querySelector('#probe').close(); return true; })()");
    s.focus("body");
    s.press("n");
    assert_eq!(read(&s, "count"), "3");
    // Switched off (the app's setting, WCAG 2.1.4): every key is the browser's again.
    s.click("[data-action='keys']");
    assert_eq!(
        s.attr("[data-action='keys']", "aria-pressed").as_deref(),
        Some("false")
    );
    s.press("n");
    s.press("3");
    assert_eq!(read(&s, "count"), "3", "keys off");
    assert_eq!(read(&s, "picked"), "1", "keys off");
    s.click("[data-action='keys']");
    s.press("n");
    assert_eq!(read(&s, "count"), "4", "keys on again");
    // The list of keys and the hint name the keys.
    let help = format!("{} dl.shortcuts", st("help"));
    let rows: Vec<String> = s.eval(&format!(
        "[...document.querySelectorAll({})].map(r => r.querySelector('dt').textContent + ' = ' + r.querySelector('dd').textContent)",
        js_string(&format!("{help} > div"))
    ));
    assert_eq!(
        rows,
        [
            "? = Show the keys",
            "N = New entry",
            "1 – 4 = pick",
            "Space / Enter = go on"
        ]
    );
    assert_eq!(
        s.text(&format!("{} .key-hint", st("key-hint"))),
        "Keys: 1 – 4 pick · F flag"
    );
    s.assert_clean();
}

#[test]
fn the_image_picker_previews_and_refuses() {
    let mut s = Session::new();
    s.open("/flows/image-picker", View::phone().lang("en"));
    let live = st("live");
    let input = format!("{live} input[type='file']");
    let preview = format!("{live} img.image-picker-preview");
    assert!(s.exists(&format!("{live} .image-picker-preview.empty")));
    pick_file(&s, &input, PNG, "dot.png", "image/png");
    s.wait_for(&preview, 3_000);
    let src = attr(&s, &preview, "src");
    assert!(src.starts_with("data:image/png;base64,"), "{src}");
    assert_eq!(
        attr(&s, &format!("{live} [data-file]"), "data-file"),
        "dot.png"
    );
    s.assert_ax("image", "Preview");
    assert!(
        s.text(&format!("{live} .file-btn"))
            .contains("Choose another")
    );
    // Remove: the picture goes and the focus moves to the file input.
    s.click(&format!("{live} .btn.ghost"));
    s.wait_for(&format!("{live} .image-picker-preview.empty"), 3_000);
    s.wait_until(
        "document.activeElement.tagName === 'INPUT' && document.activeElement.type === 'file'",
        3_000,
    );
    // Not a picture.
    pick_file(&s, &input, &b64("plain words"), "notes.txt", "text/plain");
    s.wait_for(&format!("{live} .field-error[role='alert']"), 3_000);
    assert_eq!(
        s.text(&format!("{live} .field-error")),
        "This file is not a picture."
    );
    assert!(!s.exists(&preview));
    // Too large for the limit of 64 bytes.
    let small = st("small-limit");
    pick_file(
        &s,
        &format!("{small} input[type='file']"),
        &b64(&"x".repeat(100)),
        "big.png",
        "image/png",
    );
    s.wait_for(&format!("{small} .field-error[role='alert']"), 3_000);
    assert_eq!(
        s.text(&format!("{small} .field-error")),
        "The picture is larger than 64 B."
    );
    s.screenshot("image-picker-refused");
    s.assert_clean();
}

#[test]
fn markdown_never_runs_the_source() {
    let mut s = Session::new();
    s.open("/flows/markdown", View::phone().lang("en"));
    assert_eq!(s.count(".md script"), 0);
    assert_eq!(s.count(".md b"), 0);
    assert!(
        s.text(&format!("{} .md", st("basic")))
            .contains("<b>raw</b>")
    );
    let rich = format!("{} .md", st("rich"));
    assert!(s.text(&rich).contains("<script>alert(1)</script>"));
    assert_eq!(s.count(&format!("{rich} a[href^='javascript']")), 0);
    assert_eq!(s.count(&format!("{rich} a[href='https://example.org']")), 1);
    for block in [
        "h1",
        "ul ul",
        "ol",
        "blockquote",
        "pre code",
        "table",
        "hr",
        "del",
    ] {
        assert_eq!(s.count(&format!("{rich} {block}")), 1, "{block}");
    }
    assert_eq!(
        s.attr(&format!("{} .md", st("other-language")), "lang")
            .as_deref(),
        Some("de")
    );
    s.assert_clean();
}

#[test]
fn debounce_waits_for_quiet() {
    let mut s = Session::new();
    s.open("/flows/debounce", View::phone().lang("en"));
    let quiet = format!("{} [data-quiet]", st("signal"));
    s.focus("#debounce-field");
    s.type_text("a");
    s.type_text("b");
    s.type_text("c");
    assert_eq!(attr(&s, &quiet, "data-quiet"), "", "not yet");
    s.wait_until(
        &format!(
            "document.querySelector({}).dataset.quiet === 'abc'",
            js_string(&quiet)
        ),
        3_000,
    );
    // A burst of four calls runs once.
    let _: bool = s.eval(&format!(
        "(() => {{ const b = document.querySelector({}); for (let i = 0; i < 4; i++) b.click(); return true; }})()",
        js_string(&format!("{} [data-action='ask']", st("tickets")))
    ));
    let counts = format!("{} [data-asked]", st("tickets"));
    s.sleep_ms(700);
    assert_eq!(attr(&s, &counts, "data-asked"), "4");
    assert_eq!(attr(&s, &counts, "data-answered"), "1");
    s.assert_clean();
}

#[test]
fn forced_colours_and_reduced_motion_keep_the_flows_usable() {
    let mut s = Session::new();
    s.forced_colors(true);
    s.reduced_motion(true);
    for page in ["settings", "confirm-inline", "offline-note", "editor"] {
        s.open(&format!("/flows/{page}"), View::phone().dark().lang("en"));
        s.assert_clean();
        s.assert_no_overflow();
        s.screenshot(&format!("{page}-forced-colours"));
    }
}

#[test]
fn the_base64_helper_is_right() {
    assert_eq!(b64("{\"entries\":[]}"), "eyJlbnRyaWVzIjpbXX0=");
    assert_eq!(b64("ab"), "YWI=");
    assert_eq!(b64("abc"), "YWJj");
}

// ---- 0.4.1 fixes -----------------------------------------------------------------------------

#[test]
fn the_app_frame_without_a_title_leaves_the_pages_title_alone() {
    let mut s = Session::new();
    for view in [View::phone().lang("en"), View::desktop().lang("de")] {
        s.open("/flows/app-frame-own-title", view);
        // The frame's effects have run (the language is on <html>); the page's own title stays.
        s.wait_until(
            &format!(
                "document.documentElement.getAttribute('lang') === {}",
                js_string(view.lang)
            ),
            5_000,
        );
        s.sleep_ms(300);
        assert_eq!(
            s.eval::<String>("document.title"),
            "A title of the page's own",
            "the frame overwrote the page's title ({})",
            view.slug()
        );
        s.assert_clean();
    }
}

#[test]
fn a_markdown_table_keeps_words_whole_and_letter_columns_readable() {
    let mut s = Session::new();
    for view in [
        View::small_phone().lang("en"),
        View::phone().lang("en").dark(),
    ] {
        s.open("/flows/markdown", view);
        s.assert_no_overflow();
        let table = format!("{} .md table", st("decision-table"));
        // The header "Condition" is one line, not "Co nd iti on".
        let header_lines: usize = s.eval(&format!(
            "(() => {{ const th = document.querySelector({}); const r = document.createRange(); r.selectNodeContents(th); return new Set([...r.getClientRects()].filter(x => x.width > 0).map(x => Math.round(x.top))).size; }})()",
            js_string(&format!("{table} th"))
        ));
        assert_eq!(header_lines, 1, "the header broke apart at {}", view.slug());
        // Every one-letter column is at least 2.5em (40 px) wide.
        let narrow: Vec<f64> = s.eval(&format!(
            "[...document.querySelectorAll({})].filter(c => c.textContent.trim().length === 1).map(c => c.getBoundingClientRect().width)",
            js_string(&format!("{table} td"))
        ));
        assert!(!narrow.is_empty());
        assert!(
            narrow.iter().all(|w| *w >= 39.5),
            "a one-letter cell is narrower than 2.5em at {}: {narrow:?}",
            view.slug()
        );
        // The table is wider than the phone: it scrolls in its frame, the page does not.
        let (scroll, client): (f64, f64) = s.eval(&format!(
            "(() => {{ const t = document.querySelector({}); return [t.scrollWidth, t.clientWidth]; }})()",
            js_string(&table)
        ));
        assert!(scroll > client, "{scroll} {client}");
        s.screenshot(&format!("markdown-decision-table-{}", view.slug()));
    }
    s.assert_clean();
}

//! 0.6.0: FileDrop, FileButton, `download_bytes` and DayGroupList on the gallery page
//! `/widgets/files`, in headless Chrome under the production CSP. A picked file and a dropped
//! file reach the callback with their bytes (not text: the demo's files hold cp1252 umlauts), a
//! file over the limit or of the wrong type is named and the rest of the batch goes through, the
//! zone is operable by keyboard and named in the accessibility tree, a busy zone is off,
//! `download_bytes` writes the bytes it was given, and the day groups write the markup the
//! maud twin writes.

use aba_browser_tests::{Session, View, js_string};

/// A phone in English: the texts of the fixtures.
const EN: View = View::phone().lang("en");

/// `base64` of a bank-style file in cp1252: the umlauts 0xE4 0xF6 0xFC as single bytes, then `abc`
/// (not valid UTF-8: read as text it would come out as replacement characters).
const CP1252_B64: &str = "5Pb8YWJj";
/// What the demo logs for it: name, size and its first six bytes in hex.
const CP1252_LINE: &str = "bank.csv 6 e4 f6 fc 61 62 63";

/// The section of a state on the open page.
fn st(name: &str) -> String {
    format!("[data-state='{name}']")
}

/// The lines the demo logged in the state `name`.
fn log(s: &Session, name: &str) -> Vec<String> {
    s.eval(&format!(
        "[...document.querySelectorAll({})].map(li => li.textContent)",
        js_string(&format!("{} [data-log] li", st(name)))
    ))
}

/// A file as the browser makes it: `(name, mime, base64)`.
type Sample<'a> = (&'a str, &'a str, &'a str);

/// Puts files into a file input as a person picking them does (DataTransfer) and fires `change`.
fn pick(s: &Session, input: &str, files: &[Sample]) {
    let ok: bool = s.eval(&format!(
        "(() => {{
            const input = document.querySelector({input});
            const dt = new DataTransfer();
            for (const [name, mime, data] of {files}) {{
                const bytes = Uint8Array.from(atob(data), c => c.charCodeAt(0));
                dt.items.add(new File([bytes], name, {{ type: mime }}));
            }}
            input.files = dt.files;
            input.dispatchEvent(new Event('change', {{ bubbles: true }}));
            return true;
        }})()",
        input = js_string(input),
        files = files_js(files),
    ));
    assert!(ok);
}

/// Drops files on `target` as a person dragging them from the desktop does: a `drop` event with
/// a `DataTransfer`, after the `dragenter` and `dragover` that come first.
fn drop_files(s: &Session, target: &str, files: &[Sample]) {
    let ok: bool = s.eval(&format!(
        "(() => {{
            const zone = document.querySelector({target});
            const dt = new DataTransfer();
            for (const [name, mime, data] of {files}) {{
                const bytes = Uint8Array.from(atob(data), c => c.charCodeAt(0));
                dt.items.add(new File([bytes], name, {{ type: mime }}));
            }}
            const fire = type => zone.dispatchEvent(
                new DragEvent(type, {{ dataTransfer: dt, bubbles: true, cancelable: true }}));
            fire('dragenter');
            const over = fire('dragover') === false;
            fire('drop');
            return over;
        }})()",
        target = js_string(target),
        files = files_js(files),
    ));
    assert!(
        ok,
        "dragover must be cancelled, or the browser would open the file"
    );
}

fn files_js(files: &[Sample]) -> String {
    let rows: Vec<String> = files
        .iter()
        .map(|(name, mime, data)| {
            format!(
                "[{}, {}, {}]",
                js_string(name),
                js_string(mime),
                js_string(data)
            )
        })
        .collect();
    format!("[{}]", rows.join(", "))
}

/// Base64 of `text` (the test's own small encoder: ASCII only).
fn b64(text: &str) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in text.as_bytes().chunks(3) {
        let n = chunk.iter().fold(0u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - chunk.len()));
        for i in 0..=chunk.len() {
            out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
        out.push_str(&"=".repeat(3 - chunk.len()));
    }
    out
}

#[test]
fn the_files_page_is_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page("/widgets/files");
}

#[test]
fn a_picked_file_reaches_the_callback_with_its_bytes() {
    let mut s = Session::new();
    s.open("/widgets/files", EN);
    assert_eq!(s.count("[style]"), 0, "an inline style");
    let input = format!("{} input[type='file']", st("file-drop"));
    pick(&s, &input, &[("bank.csv", "text/csv", CP1252_B64)]);
    s.wait_for(&format!("{} [data-log] li", st("file-drop")), 5_000);
    assert_eq!(
        log(&s, "file-drop"),
        [CP1252_LINE],
        "the bytes arrive as they are"
    );

    // Picking the same file again works: the input is emptied after a pick.
    pick(&s, &input, &[("bank.csv", "text/csv", CP1252_B64)]);
    s.wait_until(
        &format!(
            "document.querySelectorAll({}).length === 2",
            js_string(&format!("{} [data-log] li", st("file-drop")))
        ),
        5_000,
    );
    s.assert_clean();
}

#[test]
fn a_dropped_file_reaches_the_callback_and_the_zone_shows_the_drag() {
    let mut s = Session::new();
    s.open("/widgets/files", EN);
    let zone = format!("{} .file-drop-zone", st("file-drop"));
    drop_files(&s, &zone, &[("bank.csv", "text/csv", CP1252_B64)]);
    s.wait_for(&format!("{} [data-log] li", st("file-drop")), 5_000);
    assert_eq!(log(&s, "file-drop"), [CP1252_LINE]);
    assert!(
        !s.exists(&format!("{} .file-drop.over", st("file-drop"))),
        "the drag highlight goes away with the drop"
    );

    // While a drag is above the zone it is marked, and it is not once the drag leaves.
    let fire = |kind: &str| {
        let _: bool = s.eval(&format!(
            "document.querySelector({}).dispatchEvent(new DragEvent({}, {{ bubbles: true, cancelable: true }}))",
            js_string(&zone),
            js_string(kind)
        ));
    };
    let marked = format!("{} .file-drop.over", st("file-drop"));
    fire("dragover");
    s.wait_for(&marked, 3_000);
    fire("dragleave");
    s.wait_until(
        &format!("!document.querySelector({})", js_string(&marked)),
        3_000,
    );

    // A dropped file is held to `accept` as well (the input's own filter does not see a drop).
    drop_files(&s, &zone, &[("photo.png", "image/png", "AAAA")]);
    s.wait_for(&format!("{} .file-drop-problems", st("file-drop")), 5_000);
    assert_eq!(
        s.text(&format!("{} .file-drop-problems", st("file-drop"))),
        "photo.png is not a type this accepts."
    );
    assert_eq!(
        log(&s, "file-drop").len(),
        1,
        "the refused file did not reach the callback"
    );
    s.assert_clean();
}

#[test]
fn a_batch_names_the_files_it_refused_and_takes_the_rest() {
    let mut s = Session::new();
    s.open("/widgets/files", EN);
    let input = format!("{} input[type='file']", st("file-drop-multiple"));
    let long = b64(&"x".repeat(17));
    pick(
        &s,
        &input,
        &[
            ("small.csv", "text/csv", &b64("a,b\n1,2\n")),
            ("big.csv", "text/csv", &long),
            ("notes.pdf", "application/pdf", "AAAA"),
            ("second.csv", "text/csv", &b64("c")),
        ],
    );
    s.wait_for(
        &format!("{} [data-log] li", st("file-drop-multiple")),
        5_000,
    );
    // One batch, in the order of the picking, without the two refused files.
    assert_eq!(
        log(&s, "file-drop-multiple"),
        ["small.csv 8 61 2c 62 0a 31 2c | second.csv 1 63"]
    );
    let problems: Vec<String> = s.eval(&format!(
        "[...document.querySelectorAll({})].map(p => p.textContent)",
        js_string(&format!(
            "{} .file-drop-problems p",
            st("file-drop-multiple")
        ))
    ));
    assert_eq!(
        problems,
        [
            "big.csv is larger than 16 B.",
            "notes.pdf is not a type this accepts."
        ]
    );
    assert_eq!(
        s.attr(&input, "multiple").as_deref(),
        Some(""),
        "the input takes several files"
    );
    s.assert_clean();
}

#[test]
fn without_multiple_only_the_first_file_is_taken() {
    let mut s = Session::new();
    s.open("/widgets/files", EN);
    let zone = format!("{} .file-drop-zone", st("file-drop"));
    drop_files(
        &s,
        &zone,
        &[
            ("one.csv", "text/csv", &b64("1")),
            ("two.csv", "text/csv", &b64("2")),
        ],
    );
    s.wait_for(&format!("{} [data-log] li", st("file-drop")), 5_000);
    assert_eq!(log(&s, "file-drop"), ["one.csv 1 31"]);
}

#[test]
fn the_zone_is_named_and_operable_by_keyboard() {
    let mut s = Session::new();
    s.open("/widgets/files", EN);
    let input = format!("{} input[type='file']", st("file-drop"));
    let node = s.ax_of(&input);
    assert!(
        node.name.starts_with("Drop a file here or choose one"),
        "{}",
        node.name
    );
    assert!(
        node.name.contains("Up to 1 MB"),
        "the limit is read too: {}",
        node.name
    );

    // Tab reaches the input; the zone shows the focus ring (the input itself is hidden).
    s.focus(&input);
    s.press("Tab");
    s.press("Shift+Tab");
    let focused: bool = s.eval(&format!(
        "document.activeElement === document.querySelector({})",
        js_string(&input)
    ));
    assert!(focused, "the input has the focus: {:?}", s.focused());
    let ring: String = s.eval(&format!(
        "getComputedStyle(document.querySelector({})).outlineStyle",
        js_string(&format!("{} .file-drop-zone", st("file-drop")))
    ));
    assert_eq!(ring, "solid", "the zone shows the keyboard focus");

    let name = s
        .ax_of(&format!("{} input[type='file']", st("file-button")))
        .name;
    assert_eq!(name, "Import pack");
}

#[test]
fn a_busy_zone_is_off_until_the_app_is_done() {
    let mut s = Session::new();
    s.open("/widgets/files", EN);
    let input = format!("{} input[type='file']", st("file-drop-busy"));
    assert_eq!(s.attr(&input, "aria-busy"), None);
    pick(&s, &input, &[("a.csv", "text/csv", &b64("a"))]);
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('aria-disabled') === 'true'",
            js_string(&input)
        ),
        3_000,
    );
    assert_eq!(s.attr(&input, "aria-busy").as_deref(), Some("true"));
    // A drop in that time is ignored.
    drop_files(
        &s,
        &format!("{} .file-drop-zone", st("file-drop-busy")),
        &[("b.csv", "text/csv", &b64("b"))],
    );
    s.sleep_ms(300);
    assert_eq!(log(&s, "file-drop-busy"), ["a.csv 1 61"]);
    // The demo frees the zone after 1.2 s.
    s.wait_until(
        &format!(
            "!document.querySelector({}).hasAttribute('aria-disabled')",
            js_string(&input)
        ),
        5_000,
    );
    assert_eq!(s.attr(&input, "aria-busy"), None);
    s.assert_clean();
}

#[test]
fn a_file_button_hands_over_the_name_and_the_text() {
    let mut s = Session::new();
    s.open("/widgets/files", EN);
    let input = format!("{} input[type='file']", st("file-button"));
    pick(
        &s,
        &input,
        &[("pack.json", "application/json", &b64("{\"exercises\":[]}"))],
    );
    s.wait_for(&format!("{} [data-log] li", st("file-button")), 5_000);
    assert_eq!(log(&s, "file-button"), ["pack.json {\"exercises\":[]}"]);
    assert_eq!(
        s.attr(&input, "accept").as_deref(),
        Some(".json,application/json")
    );
    s.assert_clean();
}

#[test]
fn download_bytes_writes_the_bytes_and_tells_a_refusal() {
    let mut s = Session::new();
    s.open("/widgets/files", EN);
    // Catch the link instead of letting the browser write a file: its name and the Blob's bytes.
    let hooked: bool = s.eval(
        "(() => {
            window.__downloads = [];
            const make = URL.createObjectURL.bind(URL);
            URL.createObjectURL = blob => { window.__blob = blob; return make(blob); };
            HTMLAnchorElement.prototype.click = function () {
                window.__downloads.push({ name: this.download, type: window.__blob.type });
            };
            return true;
        })()",
    );
    assert!(hooked);
    let state = st("download-bytes");
    s.click(&format!("{state} [data-action='download-bytes']"));
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('data-download') === 'offered'",
            js_string(&format!("{state} [data-download]"))
        ),
        5_000,
    );
    let seen: serde_json::Value = s.eval_json("window.__downloads");
    assert_eq!(
        seen,
        serde_json::json!([{ "name": "probe.bin", "type": "application/octet-stream" }])
    );
    // The bytes of the Blob are exactly the ones the app gave, 0xE4 and 0xFF included.
    let bytes: Vec<u8> = {
        let started: bool = s.eval(
            "(() => { window.__bytes = null; \
             window.__blob.arrayBuffer().then(b => { window.__bytes = [...new Uint8Array(b)]; }); \
             return true; })()",
        );
        assert!(started);
        s.wait_until("window.__bytes !== null", 3_000);
        s.eval("window.__bytes")
    };
    assert_eq!(bytes, [0xE4, 0x00, 0xFF, 0x41]);

    // A browser that refuses the object address: the app is told.
    let _: bool = s.eval(
        "(() => { URL.createObjectURL = () => { throw new Error('refused by the test'); }; \
         return true; })()",
    );
    s.click(&format!("{state} [data-action='download-bytes']"));
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('data-download') === 'refused'",
            js_string(&format!("{state} [data-download]"))
        ),
        5_000,
    );
}

#[test]
fn day_groups_write_the_twins_markup_and_stick_when_asked() {
    let mut s = Session::new();
    s.open("/widgets/files", EN);
    let sticky = format!("{} .day-groups", st("day-groups"));
    // A day without rows is left out (the demo has four days, one of them empty).
    assert_eq!(s.count(&format!("{sticky} .day-group")), 3);
    assert!(!s.exists(&format!("{sticky} time[datetime='2026-12-14']")));
    // The headline of a group, as the fixture of the maud twin: the long day in a `time`.
    let heading: String = s.text(&format!("{sticky} .day-group:first-child .day-heading"));
    assert_eq!(heading, "16 Dec 2026");
    let rows: Vec<String> = s.eval(&format!(
        "[...document.querySelectorAll({})].map(li => li.textContent)",
        js_string(&format!("{sticky} .day-group:first-child li"))
    ));
    assert_eq!(rows, ["Rent", "Coffee"]);

    let position = |selector: &str| -> String {
        s.eval(&format!(
            "getComputedStyle(document.querySelector({})).position",
            js_string(selector)
        ))
    };
    assert_eq!(position(&format!("{sticky} .day-heading")), "sticky");
    let plain = format!("{} .day-groups", st("day-groups-plain"));
    assert!(!s.exists(&format!("{plain}.sticky")));
    assert_eq!(position(&format!("{plain} .day-heading")), "static");

    // The long payee wraps instead of widening the page.
    s.assert_no_overflow();
    s.assert_clean();
}

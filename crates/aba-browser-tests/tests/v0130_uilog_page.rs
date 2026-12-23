//! 0.13.0: the receiver's page `/aba/log` in a browser (the demo's local receiver, src/uilog_demo.rs): the switch, the
//! cookies it sets, no script, the deleting, both languages at 320 px, and the harness's own switches that the other
//! tests of the usage log use.

use aba_browser_tests::{Session, View, uilog_demo};

const PAGE: &str = "/aba/log";

const ON: &str = "form[action='/aba/log/on'] button";
const OFF: &str = "form[action='/aba/log/off'] button";

fn cookie(s: &Session, name: &str) -> Option<String> {
    s.cookies()
        .into_iter()
        .find(|(cookie, _)| cookie == name)
        .map(|(_, value)| value)
}

/// Runs `fetch` in the page and returns the status and the body.
fn fetch(s: &Session, method: &str, path: &str, body: &str) -> (u16, String) {
    s.eval::<bool>(&format!(
        "(() => {{ window.answer = undefined; fetch({path}, {{ method: '{method}', headers: \
         {{ 'Content-Type': 'text/plain' }}, body: {body} }}).then(async r => {{ window.answer = \
         [r.status, await r.text()]; }}); return true; }})()",
        path = aba_browser_tests::js_string(path),
        body = if body.is_empty() {
            "undefined".to_owned()
        } else {
            body.to_owned()
        },
    ));
    s.wait_until("window.answer !== undefined", 10_000);
    s.eval("window.answer")
}

/// Three lines of the moment, in JavaScript: the second is long (a press with everything).
const LINES: &str = r#"[
  `{"t":${Date.now()},"s":"aaaaaa","n":1,"e":"away","p":"/week","ms":183000}`,
  `{"t":${Date.now()},"s":"aaaaaa","n":2,"e":"press","p":"/recipes/:","at":"sheet1/form1/button2","k":"button","v":"primary","x":50,"y":80,"deep":1.5,"by":"touch","r":"close"}`,
  `{"t":${Date.now()},"s":"aaaaaa","n":3,"e":"away","p":"/week","ms":6000}`
].join("\n")"#;

/// The widest system fonts there are (a Linux desktop's DejaVu Sans, Verdana here) on the page.
fn wide_font(s: &Session) {
    s.eval::<bool>(
        "(() => { const css = new CSSStyleSheet(); \
         css.replaceSync('* { font-family: \"DejaVu Sans\", Verdana, sans-serif !important; }'); \
         document.adoptedStyleSheets = [...document.adoptedStyleSheets, css]; return true; })()",
    );
}

fn open_folds(s: &Session) {
    s.eval::<bool>(
        "(() => { document.querySelectorAll('details').forEach(d => d.open = true); return true; })()",
    );
}

#[test]
fn the_switch_sets_and_removes_the_cookies_and_the_page_has_no_script() {
    let mut s = Session::new();
    s.open_page(PAGE, View::small_phone().lang("en"));
    s.assert_clean();
    s.assert_no_overflow();
    assert_eq!(s.eval::<u32>("document.scripts.length"), 0);
    assert_eq!(cookie(&s, "aba_uilog"), None);
    s.click(ON);
    s.wait_loaded(
        "!!document.querySelector(\"form[action='/aba/log/off']\")",
        10_000,
    );
    assert_eq!(cookie(&s, "aba_uilog").as_deref(), Some("on"));
    let id = cookie(&s, "aba_uilog_id").expect("the device cookie");
    assert_eq!(id.len(), 32);
    let seen: String = s.eval("document.cookie");
    assert!(seen.contains("aba_uilog=on"), "{seen}");
    assert!(
        !seen.contains(&id) && !seen.contains("aba_uilog_id"),
        "{seen}"
    );
    assert_eq!(s.eval::<u32>("document.scripts.length"), 0);
    s.assert_clean();

    // Lines of this device reach the file and the page's fold.
    let (status, _) = fetch(&s, "POST", PAGE, LINES);
    assert_eq!(status, 204);
    assert_eq!(uilog_demo::stored(&s.url("/")).len(), 3);
    assert_eq!(uilog_demo::sends(&s.url("/")), 1);
    s.reload();
    let shown: String = s.eval("document.querySelector('pre').textContent");
    assert!(shown.contains("sheet1/form1/button2"), "{shown}");
    let text: String = s.eval("document.querySelector('main').innerText");
    assert!(text.contains("3 lines today, last at "), "{text}");

    // Delete: a press on the fold, then the red button.
    s.click("details:has(button[value='app']) > summary");
    s.click("button[value='app']");
    s.wait_loaded("document.querySelector('pre')?.textContent === ''", 10_000);
    assert!(uilog_demo::stored(&s.url("/")).is_empty());

    s.click(OFF);
    s.wait_loaded(
        "!!document.querySelector(\"form[action='/aba/log/on']\")",
        10_000,
    );
    assert_eq!(cookie(&s, "aba_uilog").as_deref(), Some("off"));
    assert_eq!(cookie(&s, "aba_uilog_id"), None);
    s.assert_clean();
}

#[test]
fn the_page_in_both_languages_at_320_px_with_long_lines_and_a_wide_font() {
    let mut s = Session::new();
    s.open_page(PAGE, View::small_phone().lang("en"));
    s.click(ON);
    s.wait_loaded(
        "!!document.querySelector(\"form[action='/aba/log/off']\")",
        10_000,
    );
    assert_eq!(fetch(&s, "POST", PAGE, LINES).0, 204);
    for (view, words) in [
        (
            View::small_phone().lang("en"),
            ["Usage log", "Stop recording", "On this computer"],
        ),
        (
            View::small_phone().lang("de").dark(),
            [
                "Nutzungsprotokoll",
                "Aufzeichnen beenden",
                "Auf diesem Computer",
            ],
        ),
        (
            View::desktop().lang("de"),
            [
                "Nutzungsprotokoll",
                "Aufzeichnen beenden",
                "Auf diesem Computer",
            ],
        ),
    ] {
        s.open_page(PAGE, view);
        let text: String = s.eval("document.body.innerText");
        for word in words {
            assert!(text.contains(word), "{word}: {text}");
        }
        open_folds(&s);
        s.assert_no_overflow();
        // Every target is at least 44 px high.
        let low: Vec<String> = s.eval(
            "[...document.querySelectorAll('button, a.btn, summary')].filter(e => e.checkVisibility() && \
             e.getBoundingClientRect().height < 44).map(e => e.outerHTML)",
        );
        assert!(low.is_empty(), "{low:?}");
        s.assert_clean();
        s.screenshot(&format!("uilog-page-{}", view.slug()));
        wide_font(&s);
        s.assert_no_overflow();
    }
}

#[test]
fn the_demos_switches_for_the_other_tests() {
    let mut s = Session::new();
    s.open_page(PAGE, View::phone().lang("en"));
    let state = fetch(&s, "GET", "/aba/log/state", "");
    assert_eq!(state.0, 200);
    assert!(
        state.1.contains("\"by_itself\":false"),
        "the demo starts with several: {}",
        state.1
    );
    assert_eq!(
        fetch(&s, "POST", "/__harness/uilog/people?n=one", "").0,
        204
    );
    assert!(
        fetch(&s, "GET", "/aba/log/state", "")
            .1
            .contains("\"by_itself\":true")
    );
    for status in ["204", "403", "404", "409", "429", "500"] {
        assert_eq!(
            fetch(
                &s,
                "POST",
                &format!("/__harness/uilog/answer?status={status}"),
                ""
            )
            .0,
            204
        );
        let expected: u16 = status.parse().unwrap();
        assert_eq!(fetch(&s, "POST", PAGE, "'x'").0, expected);
        assert_eq!(fetch(&s, "GET", "/aba/log/state", "").0, expected);
    }
    assert_eq!(
        fetch(&s, "POST", "/__harness/uilog/answer?status=html", "").0,
        204
    );
    let (status, body) = fetch(&s, "GET", "/aba/log/state", "");
    assert_eq!(status, 200);
    assert!(body.contains("<!doctype html>"), "{body}");
    assert_eq!(
        fetch(&s, "POST", "/__harness/uilog/answer?status=real", "").0,
        204
    );
    assert!(fetch(&s, "GET", "/aba/log/state", "").1.starts_with('{'));
    assert_eq!(
        uilog_demo::sends(&s.url("/")),
        6,
        "every send counts, the overridden ones too"
    );
    assert!(uilog_demo::stored(&s.url("/")).is_empty());
}

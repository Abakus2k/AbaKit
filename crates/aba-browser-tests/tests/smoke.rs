//! The harness's own checks (owner: foundation): the gallery's index under the production CSP in
//! headless Chrome, the CSP check itself (a page that breaks the CSP must be caught), and the
//! maud pages' index.

use aba_browser_tests::{Session, View};

#[test]
fn the_gallery_index_is_clean_under_the_production_csp() {
    let mut s = Session::new();
    s.open("/", View::phone());
    s.assert_clean();
    s.assert_no_overflow();
    s.assert_ax("heading", "AbaKit gallery");
    // The answer carries aba-kit's production CSP (security_headers).
    let csp: String = s.eval(
        "(async () => (await fetch(location.pathname)).headers.get('content-security-policy'))()",
    );
    assert_eq!(csp, aba_kit::http::CONTENT_SECURITY_POLICY);
    // The switches reached <html>.
    assert_eq!(s.attr("html", "data-palette").as_deref(), Some("aba"));
    assert_eq!(s.attr("html", "data-theme").as_deref(), Some("light"));
    assert_eq!(s.attr("html", "lang").as_deref(), Some("de"));
    s.screenshot("index-390-light");
    s.open("/", View::desktop().dark().lang("en"));
    s.assert_clean();
    s.assert_no_overflow();
    assert_eq!(s.attr("html", "data-theme").as_deref(), Some("dark"));
    s.screenshot("index-1280-dark");
}

#[test]
fn the_harness_catches_a_csp_violation() {
    let mut s = Session::new();
    s.open_raw("/__harness/csp-violation");
    let problems = s.problems();
    assert!(
        problems.iter().any(|p| p.starts_with("CSP: style-src")),
        "no inline-style violation seen: {problems:?}"
    );
    assert!(
        problems.iter().any(|p| p.starts_with("CSP: script-src")),
        "no inline-script violation seen: {problems:?}"
    );
    // The inline script did not run.
    let title: String = s.eval("document.title");
    assert_eq!(title, "CSP check");
}

#[test]
fn the_maud_index_is_clean_under_the_production_csp() {
    let mut s = Session::new();
    s.open_page("/maud", View::phone());
    s.assert_clean();
    s.assert_no_overflow();
    s.assert_ax("heading", "Maud twins");
}

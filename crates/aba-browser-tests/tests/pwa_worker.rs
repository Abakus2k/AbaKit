//! The installable-app module (`aba_kit::pwa`) in headless Chrome: the kit's worker registers
//! under the production CSP, the manifest and the register script load, the offline page appears
//! when the app is stopped (and the live page again when it is back), and a form sent offline
//! gets the page with "Not saved".

use aba_browser_tests::{Session, View};

// The test server stays up; "the app is stopped" is what a sign-on proxy shows then: 502 on
// every path (the worker's own fetch is not the page's, so DevTools' offline switch does not
// reach it). A failed connection and a hanging one are the same branch of the worker: its
// logic is checked against fake events in the kit's own tests.
fn stop_the_app(s: &Session) {
    let _: String = s.eval("fetch('/pwa-demo/down').then((r) => r.text())");
}

fn start_the_app(s: &Session) {
    let _: String = s.eval("fetch('/pwa-demo/up').then((r) => r.text())");
}

#[test]
fn the_worker_shows_the_offline_page_and_the_live_page_comes_back() {
    let mut s = Session::new();
    s.open_page("/pwa-demo", View::phone());
    assert_eq!(s.text("#live"), "Live page");
    // The head has the manifest, the icon and the register script, and the shell wrote one
    // viewport.
    assert_eq!(
        s.count("link[rel=manifest][href='/manifest.webmanifest']"),
        1
    );
    assert_eq!(s.count("meta[name=apple-mobile-web-app-title]"), 1);
    assert_eq!(s.count("meta[name=viewport]"), 1);
    // The worker is registered with the scope of the whole app and controls the page once it
    // is active (install stored the shell, skipWaiting and clients.claim took over).
    s.wait_until("navigator.serviceWorker.controller !== null", 20_000);
    let scope: String = s.eval("navigator.serviceWorker.getRegistration().then((r) => r.scope)");
    let path: String = s.eval("new URL(location.origin + '/').pathname");
    assert_eq!(path, "/");
    assert!(
        scope.ends_with('/') && scope.starts_with(&s.url("/")),
        "{scope}"
    );
    let manifest: serde_json::Value =
        s.eval_json("fetch('/manifest.webmanifest').then((r) => r.json())");
    assert_eq!(manifest["short_name"], "Planner");
    assert_eq!(manifest["display"], "standalone");

    // With the app stopped: the worker's offline page, in the stored theme.
    stop_the_app(&s);
    s.reload();
    assert_eq!(s.text("h1"), "Offline");
    assert_eq!(
        s.text(".empty-text"),
        "Planner runs on abaserver and is reachable only over Tailscale. Turn Tailscale on, then reload."
    );
    assert_eq!(s.text("title"), "Offline");
    // The "Not saved" line is there for a form and hidden for a page.
    assert!(s.eval::<bool>("document.querySelector('[data-not-saved]').hidden"));
    // The stylesheet came from the worker's store: its centred empty state applies.
    let align: String = s.eval("getComputedStyle(document.querySelector('.empty')).textAlign");
    assert_eq!(align, "center");
    assert_eq!(s.count("script:not([src])"), 0);

    // The network is back: a reload (the link on the page) shows the live page again.
    start_the_app(&s);
    s.click("a.btn.primary");
    s.wait_until("document.querySelector('#live') !== null", 10_000);
    assert_eq!(s.text("#live"), "Live page");
    s.assert_clean();
}

#[test]
fn a_form_sent_offline_gets_the_page_with_not_saved() {
    let mut s = Session::new();
    s.open_page("/pwa-demo", View::phone());
    s.wait_until("navigator.serviceWorker.controller !== null", 20_000);
    stop_the_app(&s);
    s.click("#send");
    s.wait_until(
        "document.querySelector('[data-not-saved]') !== null",
        10_000,
    );
    assert!(!s.eval::<bool>("document.querySelector('[data-not-saved]').hidden"));
    assert_eq!(
        s.text("[data-not-saved]"),
        "Not saved. The change was not sent."
    );
    // Never sent: the server did not answer it.
    assert_eq!(s.count("#saved"), 0);
    start_the_app(&s);
    s.assert_clean();
}

//! The browser test of the app frame that is replaced by another app frame: a client-side
//! navigation from one gallery page that draws its own `AppFrame` to another (and back) must log
//! nothing, keep the page alive and show the new frame's toasts. Before 0.7.0 the new frame took
//! the disposed toasts of the old one from the owner's context, its toast area read a dead
//! signal and the wasm instance aborted. The test fails without the change in `AppFrame`.

use aba_browser_tests::{Session, View};

/// The page that gives the document its own title.
const OWN_TITLE: &str = "A title of the page's own";

/// Follows the in-page link to the other frame and waits for its heading, without a page load.
fn go_to(s: &Session, link: &str, heading: &str) {
    let loads = s.loads();
    s.click(link);
    s.wait_until(
        &format!(
            "document.querySelector('main h1') && document.querySelector('main h1').textContent === {}",
            aba_browser_tests::js_string(heading)
        ),
        10_000,
    );
    assert_eq!(
        s.loads(),
        loads,
        "the link made a page load, not a client-side navigation"
    );
}

/// The frame's toast area shows a toast the page asks for.
fn shows_a_toast(s: &Session) {
    s.click("[data-action='toast']");
    s.wait_for(".toasts .toast", 3_000);
    assert!(s.text(".toasts").contains("Saved."));
}

#[test]
fn one_app_frame_replaced_by_another_stays_alive_and_shows_its_toasts() {
    let mut s = Session::new();
    for view in [View::phone().lang("en"), View::desktop().lang("de")] {
        s.open("/flows/app-frame", view);
        s.assert_clean();
        let saved = if view.lang == "de" {
            "Gespeichert."
        } else {
            "Saved."
        };
        for _ in 0..2 {
            // Frame to frame, and back: the old frame's toasts are gone, the new frame has its own.
            go_to(&s, "[data-action='other-frame']", OWN_TITLE);
            s.assert_clean();
            s.click("[data-action='toast']");
            s.wait_for(".toasts .toast", 3_000);
            assert!(s.text(".toasts").contains(saved), "{}", view.slug());
            s.assert_clean();
            go_to(&s, "[data-action='other-frame']", "Start");
            s.assert_clean();
            s.click("[data-action='toast']");
            s.wait_for(".toasts .toast", 3_000);
            assert!(s.text(".toasts").contains(saved), "{}", view.slug());
            s.assert_clean();
        }
    }
}

#[test]
fn leaving_a_frame_for_a_page_without_one_is_still_clean() {
    let mut s = Session::new();
    s.open("/flows/app-frame", View::phone().lang("en"));
    shows_a_toast(&s);
    // The link to the flows leaves the frame; the gallery's own page has no frame.
    s.click("a[href='/flows']");
    s.wait_until("location.pathname === '/flows'", 10_000);
    s.assert_clean();
}

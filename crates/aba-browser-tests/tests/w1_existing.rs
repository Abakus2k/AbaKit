//! Owner: W1 (existing widgets). Browser tests of the widgets of 0.3 (gallery area `/existing/...`): the ARIA tabs pattern with arrow, Home and End keys, announced field errors, toast pause on hover and focus and errors as alerts, ConfirmSheet's focus on the safe button, the Shell's title, lang and focus after a navigation, and every page in every view (`check_page`).
//!
//! Run: see docs/conventions.md, "Browser tests" (one Chrome per `Session`, at most
//! `ABA_BROWSERS` at once).

use aba_browser_tests::{Session, View};

#[test]
fn the_feedback_page_is_clean_in_every_view() {
    let mut s = Session::new();
    s.check_page("/existing/feedback");
    s.open("/existing/feedback", View::phone().lang("en"));
    s.assert_ax("button", "Try again");
}

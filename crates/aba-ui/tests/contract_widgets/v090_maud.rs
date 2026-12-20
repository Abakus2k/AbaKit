//! The markup contract of what 0.9.0 adds around the maud twins of the browse widgets: the Leptos
//! `ScrollMore` (0.8.0) had no fixture, only browser tests; its two states are now compared with
//! files in tests/contract/widgets/, beside the maud twin's own (`maud/scroll-more*`, an `a` where
//! this one has a `button`: tests/contract_maud/v090_maud.rs). Start with `use super::*;` to get
//! `check`, `render`, `text`, `aba_ui::*` and `leptos::prelude::*`.

use super::*;

/// Every fixture of tests/contract/widgets/ this file compares (`widgets/<name>`).
pub(super) const TESTED: &[&str] = &["widgets/scroll-more", "widgets/scroll-more-busy"];

#[test]
fn scroll_more_is_a_quiet_button_in_its_end_element() {
    check("widgets/scroll-more", || {
        view! { <ScrollMore on_more=Callback::new(|()| {}) busy=false done=false /> }
    });
}

#[test]
fn scroll_more_while_loading_is_busy_disabled_by_aria_and_shows_a_spinner() {
    check("widgets/scroll-more-busy", || {
        view! { <ScrollMore on_more=Callback::new(|()| {}) busy=true done=false /> }
    });
}

#[test]
fn scroll_more_renders_nothing_once_everything_is_loaded() {
    let html = render(Lang::English, || {
        view! { <ScrollMore on_more=Callback::new(|()| {}) busy=false done=true /> }
    });
    assert!(!html.contains("scroll-more"), "{html}");
}

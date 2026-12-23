//! 0.13.0, the maud-only parts of a server page that refresh in place: `LivePage` and `LivePart`
//! (`check` and `EN` come from the parent file).

use super::*;

use aba_kit::ui::{LivePage, LivePart};

/// Every fixture this file compares, as `<folder>/<name>`.
pub(super) const TESTED: &[&str] = &["maud/live-page", "maud/live-part"];

#[test]
fn a_live_part_wraps_its_content_and_keeps_its_words() {
    check(
        "maud/live-part",
        LivePart::new("checks", html! { p { "3 of 12 checks fail" } })
            .say("3 of 12 checks fail")
            .render(),
    );
    let silent = LivePart::new("host", "up").render().into_string();
    assert_eq!(
        silent,
        r#"<div class="live-part" data-live="host">up</div>"#
    );
}

#[test]
fn a_live_page_is_a_line_with_room_and_a_status_region() {
    check("maud/live-page", LivePage::new(EN, 1_700_000_000).render());
    let german = LivePage::new(Lang::German, 1_700_000_000)
        .every(60)
        .stale_after(600)
        .render()
        .into_string();
    assert_styled(&german, CSS, &[]);
    assert_csp_clean(&german);
    assert!(
        german.contains(r#"data-every="60" data-stale="600" data-stale-text="Seit {n} Minuten nicht aktualisiert""#),
        "{german}"
    );
}

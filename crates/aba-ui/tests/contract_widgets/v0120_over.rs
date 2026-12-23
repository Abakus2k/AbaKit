//! 0.12.0: the notice over everything, as it is written (its move into the layer needs a browser:
//! `v0120_over.rs` of aba-browser-tests).

use super::*;

/// The fixtures this file compares.
pub(super) const TESTED: &[&str] = &["widgets/notice-over"];

#[test]
fn a_notice_over_everything_is_a_hidden_place_around_the_notice() {
    check("widgets/notice-over", || {
        view! {
            <Notice
                over=true
                kind=NoticeKind::Error
                size=NoticeSize::Big
                title="Take cover"
                text="The gate is falling."
                actions=|| view! { <Button label="Seen" /> }
            />
        }
    });
}

#[test]
fn announce_and_flash_change_nothing_over_everything() {
    let html = render_with(Lang::English, &["wide"], || {
        view! { <Notice over=true text="x" announce=true flash=true class="wide" /> }
    });
    assert!(html.contains(r#"class="notice info over wide""#), "{html}");
    assert!(!html.contains("role="), "{html}");
}

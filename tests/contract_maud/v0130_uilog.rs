//! 0.13.0: the usage log's section of a server page. Without its page (`ui_log_section(_, false)`) it
//! needs a request that records; that form is compared in src/theme.rs.

use aba_kit::ui::ui_log_section;

use super::*;

pub(super) const TESTED: &[&str] = &["maud/usage-log"];

#[test]
fn the_usage_log_section_with_its_page_matches_its_fixture() {
    check("maud/usage-log", ui_log_section(EN, true));
}

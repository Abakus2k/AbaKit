//! The maud twin of the head of a screen (`PageHead`). `check` and `EN` come from the parent file.

use super::*;

use aba_kit::ui::PageHead;

/// Every fixture this file compares, as `<folder>/<name>`.
pub(super) const TESTED: &[&str] = &[
    "widgets/page-head",
    "widgets/page-head-beside",
    "widgets/page-head-german",
    "widgets/page-head-hidden",
    "widgets/page-head-title",
];

#[test]
fn a_page_head_in_each_form() {
    check(
        "widgets/page-head-title",
        PageHead::new(EN, "Pancakes").render(),
    );
    check(
        "widgets/page-head",
        PageHead::new(EN, "Pancakes")
            .back("Recipes", "/recipes")
            .sub("Four people, 20 minutes")
            .actions(Button::new("Add to week"))
            .render(),
    );
    check(
        "widgets/page-head-german",
        PageHead::new(Lang::German, "Pfannkuchen")
            .back("Rezepte", "/recipes")
            .sub("Vier Personen, 20 Minuten")
            .actions(Button::new("In die Woche"))
            .render(),
    );
    check_with(
        "widgets/page-head-beside",
        &["wide-head"],
        PageHead::new(EN, "Pancakes")
            .back("Recipes", "/recipes")
            .actions(IconButton::new(Icon::Edit, "Edit"))
            .beside()
            .class("wide-head")
            .render(),
    );
    check(
        "widgets/page-head-hidden",
        PageHead::new(EN, "Live").hide_title().render(),
    );
}

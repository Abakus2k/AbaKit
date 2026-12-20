//! The maud twins that 0.9.0 adds from the 0.8.0 browse widgets: chips with an icon and icon-only
//! chips (`ChoiceChips`), the end-of-list link (`ScrollMore`) and the pager of a detail page
//! (`Pager`). Chips compare the fixtures aba-ui's `CheckChips` matches (`widgets/chips-icons*`);
//! the link and the pager have a fixture of their own in tests/contract/maud/ (an `a` where the
//! Leptos widget has a `button`; the pager has no live region and no dialog). Start with
//! `use super::*;` to get `check` and `EN`.

use aba_kit::ui::{ChoiceChips, Pager, ScrollMore};

use super::*;

/// Every fixture this file compares, as `<folder>/<name>`; `contract_maud.rs` joins it with the
/// others (the `maud/` folder must be covered completely).
pub(super) const TESTED: &[&str] = &[
    "widgets/chips-icons",
    "widgets/chips-icons-only",
    "widgets/scroll-more",
    "widgets/scroll-more-busy",
    "maud/scroll-more",
    "maud/scroll-more-busy",
    "maud/pager",
    "maud/pager-first",
];

// ---- chips ------------------------------------------------------------------------------

fn diet(icons_only: bool) -> ChoiceChips {
    let group = ChoiceChips::check("Diet", "diet")
        .chip(
            ChoiceChip::new("veg", "Vegetarian")
                .icon(Icon::Check)
                .checked(true),
        )
        .chip(ChoiceChip::new("quick", "Quick").icon(Icon::Clock));
    if icons_only {
        group.icons_only()
    } else {
        group
    }
}

#[test]
fn chips_with_an_icon_match_the_fixture_of_the_leptos_chips() {
    check("widgets/chips-icons", diet(false).render());
}

#[test]
fn icon_only_chips_match_the_fixture_and_every_one_has_a_tooltip() {
    let group = ChoiceChips::check("Diet", "diet")
        .icons_only()
        .chip(
            ChoiceChip::new("veg", "Vegetarian")
                .icon(Icon::Check)
                .checked(true),
        )
        .chip(
            ChoiceChip::new("quick", "Quick")
                .icon(Icon::Clock)
                .title("Under 30 minutes"),
        );
    check("widgets/chips-icons-only", group.render());
    // Without the group's switch the same chips show their text.
    let plain = diet(false).render().into_string();
    assert!(
        !plain.contains("icon-only") && !plain.contains("sr-only\">Quick"),
        "{plain}"
    );
    // A blank title is none: the tooltip is the text.
    let blank = ChoiceChips::radio("Sort", "sort")
        .icons_only()
        .chip(
            ChoiceChip::new("new", "Newest")
                .icon(Icon::Clock)
                .title("  "),
        )
        .render()
        .into_string();
    assert!(
        blank.contains(r#"type="radio" name="sort" value="new" title="Newest""#),
        "{blank}"
    );
}

#[test]
fn the_functions_of_before_write_what_they_did() {
    // check_chips and radio_chips are the builder with no icon: markup unchanged.
    let old = check_chips(
        "Diet",
        "diet",
        [ChoiceChip::new("veg", "Vegetarian").checked(true)],
    );
    let new = ChoiceChips::check("Diet", "diet")
        .chip(ChoiceChip::new("veg", "Vegetarian").checked(true))
        .render();
    assert_eq!(old.into_string(), new.into_string());
    let radio = radio_chips("Sort", "sort", [ChoiceChip::new("new", "Newest")]).into_string();
    assert!(radio.contains(r#"<input class="chip-input" type="radio" name="sort" value="new">"#));
}

// ---- ScrollMore --------------------------------------------------------------------------

#[test]
fn scroll_more_is_a_link_to_the_next_page_with_the_list_it_fills() {
    check(
        "maud/scroll-more",
        ScrollMore::new(EN, "/recipes?page=3")
            .list("recipes")
            .margin_px(400)
            .render(),
    );
}

#[test]
fn scroll_more_busy_has_the_markup_of_the_leptos_busy_state() {
    check(
        "maud/scroll-more-busy",
        ScrollMore::new(EN, "/recipes?page=3").busy(true).render(),
    );
}

/// The Leptos widget is a button and the twin a link; everything else of the two is the same
/// markup: the same classes, the same texts, the same busy attributes. Compared here with the
/// button's fixture after the one element name and its attribute are given the link's.
#[test]
fn scroll_more_differs_from_the_leptos_one_only_in_the_link() {
    for (leptos, twin, busy) in [
        ("widgets/scroll-more", "maud/scroll-more", false),
        ("widgets/scroll-more-busy", "maud/scroll-more-busy", true),
    ] {
        let button = fixture(leptos)
            .replace("<button", "<a")
            .replace("</button>", "</a>")
            .replace(r#" type="button""#, "");
        let link = fixture(twin);
        for part in [
            r#"class="btn ghost scroll-more-btn""#,
            if busy {
                r#"aria-busy="true" aria-disabled="true""#
            } else {
                "Load more"
            },
        ] {
            assert!(
                button.contains(part) && link.contains(part),
                "{part}\n{button}\n{link}"
            );
        }
    }
}

// ---- Pager -------------------------------------------------------------------------------

#[test]
fn a_pager_is_two_links_around_the_position() {
    check(
        "maud/pager",
        Pager::new(EN, Some("/leeks/2"), Some("/leeks/4"))
            .position(3, 40)
            .render(),
    );
}

#[test]
fn a_pager_at_the_first_item_has_no_previous_link_and_is_named() {
    check(
        "maud/pager-first",
        Pager::new(EN, None, Some("/recipes/2"))
            .position(1, 5)
            .labels("Previous recipe", "Next recipe")
            .label("Recipes")
            .render(),
    );
}

/// The arrows are the Sheet's arrows: the same classes, icons, names and position text as the
/// Leptos fixture `flows/sheet-pager`, only links instead of buttons and no live region.
#[test]
fn the_pager_says_what_the_sheets_pager_says() {
    let sheet = fixture("flows/sheet-pager");
    let html = Pager::new(EN, None, Some("/i/4"))
        .position(3, 40)
        .render()
        .into_string();
    for part in [
        r#"aria-label="Previous" title="Previous""#,
        r#"aria-label="Next" title="Next""#,
        r#"<span class="sheet-position">3 of 40</span>"#,
        r#"aria-disabled="true""#,
    ] {
        assert!(sheet.contains(part), "the Sheet fixture says {part}");
        assert!(html.contains(part), "the pager says {part}: {html}");
    }
    assert!(
        !html.contains("aria-live"),
        "no live region on a page that loads in full"
    );
}

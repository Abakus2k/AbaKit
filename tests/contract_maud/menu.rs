//! The maud twin of the action menu (0.9.0, docs/markup-contract.md section 5d): a native
//! `details` with links and one-button forms in its list, compared with `maud/action-menu`. The
//! Leptos widget has its own markup (a popup with `role=menu`, tests/contract/widgets/action-menu-*)
//! because a script gives it the keys; the twin keeps to what works without one.

use super::*;

use aba_kit::ui::{ActionMenu, MenuItem};

/// Every fixture this file compares, as `<folder>/<name>`; `contract_maud.rs` joins it with the
/// others (the `maud/` folder must be covered completely).
pub(super) const TESTED: &[&str] = &["maud/action-menu"];

#[test]
fn an_action_menu_is_a_details_of_links_and_forms() {
    check(
        "maud/action-menu",
        ActionMenu::new(EN)
            .item(MenuItem::link("Edit", "/recipes/7/edit").icon(Icon::Edit))
            .item(
                MenuItem::post("Delete", "/recipes/7/delete")
                    .hidden("back", "/recipes")
                    .icon(Icon::Trash)
                    .danger(),
            )
            .item(MenuItem::post("Archive", "/recipes/7/archive").disabled())
            .item(MenuItem::link("Share", "/recipes/7/share").disabled())
            .render(),
    );
}

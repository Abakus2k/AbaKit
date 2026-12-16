//! The markup contract of the floating button and the dock of 0.7.0 (docs/markup-contract.md,
//! section 2): each state is rendered on the host (Leptos' `ssr`) and compared with its fixture
//! in tests/contract/dock/, which the maud twin matches too (tests/contract_dock.rs of aba-kit).
//! The placement (above the tab bar, beside the side navigation, under the toasts) is tested in
//! the browser (crates/aba-browser-tests/tests/v070_dock.rs).
//!
//! The one built-in text is the dock's name when the app gives none; it is tested in both
//! languages. The floating button's label is the app's own.

use aba_ui::*;
use leptos::prelude::*;

fn render<V: IntoView + 'static>(lang: Lang, build: impl FnOnce() -> V) -> String {
    let html = in_lang(lang, || build().to_html());
    aba_contract::assert_csp_clean(&html);
    aba_contract::assert_styled(&html, aba_kit::theme::CSS, &[]);
    html
}

fn check<V: IntoView + 'static>(name: &str, build: impl FnOnce() -> V) -> String {
    let html = render(Lang::English, build);
    aba_contract::assert_fixture(name, &html);
    html
}

/// Every fixture of tests/contract/dock/ this file compares.
const TESTED: &[&str] = &[
    "dock/dock",
    "dock/dock-start",
    "dock/fab",
    "dock/fab-extended",
    "dock/fab-link",
    "dock/fab-submit-disabled",
];

#[test]
fn every_dock_fixture_is_compared() {
    aba_contract::assert_every_fixture_tested("dock", TESTED);
}

#[test]
fn an_icon_only_button_is_named_by_its_label_and_its_tooltip() {
    check("dock/fab", || {
        view! { <FloatingButton label="New recipe" icon=Icon::Plus /> }
    });
}

#[test]
fn an_extended_button_is_named_by_its_text() {
    check("dock/fab-extended", || {
        view! { <FloatingButton label="New recipe" icon=Icon::Plus extended=true /> }
    });
}

#[test]
fn the_extended_state_follows_a_signal() {
    let (shown, hidden) = (
        render(Lang::English, || {
            let extended = RwSignal::new(true);
            view! { <FloatingButton label="Add" icon=Icon::Plus extended /> }
        }),
        render(Lang::English, || {
            let extended = RwSignal::new(false);
            view! { <FloatingButton label="Add" icon=Icon::Plus extended /> }
        }),
    );
    assert!(shown.contains("fab extended") && shown.contains("<span>Add</span>"));
    assert!(!shown.contains("aria-label"), "{shown}");
    assert!(hidden.contains(r#"class="fab""#) && hidden.contains(r#"aria-label="Add""#));
    assert!(!hidden.contains("<span>"), "{hidden}");
}

#[test]
fn a_button_with_an_address_is_a_link_in_the_start_corner() {
    check("dock/fab-link", || {
        view! {
            <FloatingButton
                label="New recipe"
                icon=Icon::Plus
                href="/recipes/new"
                side=DockSide::Start
            />
        }
    });
}

#[test]
fn a_button_can_submit_its_form_and_be_disabled() {
    check("dock/fab-submit-disabled", || {
        view! { <FloatingButton label="Save" icon=Icon::Check submit=true disabled=true /> }
    });
}

#[test]
fn a_dock_is_a_named_region_holding_the_apps_content() {
    check("dock/dock", || {
        view! {
            <Dock label="Given values">
                <p>"x = 3"</p>
            </Dock>
        }
    });
}

#[test]
fn a_dock_without_a_name_has_the_built_in_one_in_both_languages() {
    let en = check("dock/dock-start", || {
        view! {
            <Dock side=DockSide::Start id="values">
                <p>"x = 3"</p>
            </Dock>
        }
    });
    assert!(en.contains(r#"aria-label="Pinned panel""#), "{en}");
    let de = render(Lang::German, || {
        view! {
            <Dock>
                <p>"x = 3"</p>
            </Dock>
        }
    });
    assert!(de.contains(r#"aria-label="Angeheftetes Panel""#), "{de}");
}

#[test]
fn the_apps_class_is_added_after_the_widgets_own() {
    // The app's class is its own layout class: the theme has no rule for it.
    let html = in_lang(Lang::English, || {
        view! {
            <FloatingButton label="Add" icon=Icon::Plus class="wide" />
            <Dock class="wide">"x"</Dock>
        }
        .to_html()
    });
    aba_contract::assert_styled(&html, aba_kit::theme::CSS, &["wide"]);
    assert!(html.contains(r#"class="fab wide""#), "{html}");
    assert!(html.contains(r#"class="dock wide""#), "{html}");
}

#[test]
fn a_disabled_link_leaves_the_tab_order_and_says_it_is_disabled() {
    let html = render(Lang::English, || {
        view! { <FloatingButton label="New recipe" icon=Icon::Plus href="/recipes/new" disabled=true /> }
    });
    assert!(html.contains(r#"aria-disabled="true""#), "{html}");
    assert!(html.contains(r#"tabindex="-1""#), "{html}");
    let live = render(Lang::English, || {
        view! { <FloatingButton label="New recipe" icon=Icon::Plus href="/recipes/new" /> }
    });
    assert!(
        !live.contains("tabindex") && !live.contains("aria-disabled"),
        "{live}"
    );
}

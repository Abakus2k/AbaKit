//! The head of a screen (`PageHead`): fixtures `widgets/page-head*`, which the maud twin matches too,
//! and the two twins side by side in German. Where its parts stand is tested in the browser
//! (crates/aba-browser-tests/tests/v0130_head.rs).

use aba_kit::ui as maud_ui;
use maud::Render;

use super::*;

/// Every fixture this file compares.
pub(super) const TESTED: &[&str] = &[
    "widgets/page-head",
    "widgets/page-head-beside",
    "widgets/page-head-german",
    "widgets/page-head-hidden",
    "widgets/page-head-title",
];

fn edit() -> impl IntoView {
    view! { <IconButton icon=Icon::Edit label="Edit" /> }
}

#[test]
fn a_head_with_a_title_only() {
    check("widgets/page-head-title", || {
        view! { <PageHead title="Pancakes" /> }
    });
}

#[test]
fn a_full_head() {
    check("widgets/page-head", || {
        view! {
            <PageHead
                title="Pancakes"
                back=("Recipes", "/recipes")
                sub="Four people, 20 minutes"
                actions=|| view! { <Button label="Add to week" /> }
            />
        }
    });
    let german = render(Lang::German, || {
        view! {
            <PageHead
                title="Pfannkuchen"
                back=PageBack::new("Rezepte", "/recipes")
                sub="Vier Personen, 20 Minuten"
                actions=|| view! { <Button label="In die Woche" /> }
            />
        }
    });
    aba_contract::assert_fixture("widgets/page-head-german", &german);
}

#[test]
fn icon_buttons_beside_the_title() {
    let head = || {
        view! {
            <PageHead
                title="Pancakes"
                back=("Recipes", "/recipes")
                actions=edit
                actions_beside=true
                class="wide-head"
            />
        }
    };
    check_with("widgets/page-head-beside", &["wide-head"], head);
}

#[test]
fn a_title_that_is_only_heard() {
    check("widgets/page-head-hidden", || {
        view! { <PageHead title="Live" hide_title=true /> }
    });
}

#[test]
fn both_twins_write_every_form_alike_in_both_languages() {
    for lang in [Lang::English, Lang::German] {
        let same = |leptos: String, maud: maud_ui::PageHead| {
            assert_eq!(
                aba_contract::norm(&leptos),
                aba_contract::norm(&maud.render().into_string())
            );
        };
        same(
            in_lang(lang, || view! { <PageHead title="Soup" /> }.to_html()),
            maud_ui::PageHead::new(lang, "Soup"),
        );
        same(
            in_lang(lang, || {
                view! {
                    <PageHead title="Soup" back=("Lists & more", "/a?b=1&c=2") sub="" actions=|| () />
                }
                .to_html()
            }),
            maud_ui::PageHead::new(lang, "Soup")
                .back("Lists & more", "/a?b=1&c=2")
                .sub("")
                .actions(""),
        );
        same(
            in_lang(lang, || {
                view! {
                    <PageHead title="" back=("Soups", "/s") actions=edit actions_beside=true class=" a " />
                }
                .to_html()
            }),
            maud_ui::PageHead::new(lang, "")
                .back("Soups", "/s")
                .actions(maud_ui::IconButton::new(maud_ui::Icon::Edit, "Edit"))
                .beside()
                .class(" a "),
        );
        same(
            in_lang(lang, || {
                view! { <PageHead title="Live" hide_title=true sub="Since noon" /> }.to_html()
            }),
            maud_ui::PageHead::new(lang, "Live")
                .hide_title()
                .sub("Since noon"),
        );
    }
}

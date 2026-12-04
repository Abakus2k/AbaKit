//! Owner: blocks (the 0.5.0 wave; docs/conventions.md, section 13). The markup contract of what
//! this worker adds to its widgets in 0.5.0 (rows, disclosure, table, notice, avatar and image):
//! each new state rendered on the host and compared with its fixture in tests/contract/widgets/,
//! as the tests of 0.4 in `contract_widgets.rs` do. Start with `use super::*;` to get `check`,
//! `render`, `text`, `aba_ui::*` and `leptos::prelude::*`. The Markdown tests are in
//! tests/contract_flows/blocks.rs.

use super::*;

/// Every fixture of tests/contract/widgets/ this file compares (`widgets/<name>`); the coverage
/// test in `contract_widgets.rs` joins it with the others.
pub(super) const TESTED: &[&str] = &[
    "widgets/avatar-crop",
    "widgets/avatar-fill",
    "widgets/avatar-whole",
    "widgets/disclosure-heading",
    "widgets/image-fallback-fill",
    "widgets/image-fill",
    "widgets/notice-flash",
    "widgets/notice-info",
    "widgets/row-list-actions",
    "widgets/row-list-current",
    "widgets/row-list-quiet",
    "widgets/table-footer",
    "widgets/table-row-class",
    "widgets/table-stacked",
];

// ---- rows ------------------------------------------------------------------------------------

#[test]
fn a_row_has_its_own_actions_and_a_fold_the_row_wide() {
    check("widgets/row-list-actions", || {
        view! {
            <RowList>
                <Row
                    title="Water the plants"
                    meta="Today"
                    actions=|| view! { <Button label="Done" /> }
                    below=|| {
                        view! {
                            <Disclosure title="Rename">
                                <p>"A form."</p>
                            </Disclosure>
                        }
                    }
                />
                <Row title="Plank" value="2:00" actions=|| view! { <Button label="Edit" /> } />
            </RowList>
        }
    });
}

#[test]
fn the_current_row_says_so() {
    check("widgets/row-list-current", || {
        view! {
            <RowList>
                <Row title="Monday" value="45 min" />
                <Row title="Tuesday" meta="Today" value="30 min" current=true />
            </RowList>
        }
    });
}

#[test]
fn a_quiet_row_has_its_class() {
    check("widgets/row-list-quiet", || {
        view! {
            <RowList>
                <Row title="Monday" meta="Done" value="45 min" quiet=true />
                <Row title="Tuesday" value="30 min" />
            </RowList>
        }
    });
    // A state that changes while shown follows its signal, and the app's class stays.
    let html = render(Lang::English, || {
        let done = RwSignal::new(true);
        let today = RwSignal::new(false);
        view! { <Row title="Monday" quiet=done current=today class="muted" /> }
    });
    assert!(html.contains(r#"class="row quiet muted""#), "{html}");
    assert!(!html.contains("aria-current"), "{html}");
}

// ---- disclosure ------------------------------------------------------------------------------

#[test]
fn a_disclosure_has_a_heading_an_id_and_an_open_state_the_app_holds() {
    check("widgets/disclosure-heading", || {
        let open = RwSignal::new(true);
        view! {
            <Disclosure title="Nutrition" heading=3 id="nutrition" bind=open>
                <p>"Per serving."</p>
            </Disclosure>
        }
    });
    // Closed by the app: no open attribute; the count stays after the heading.
    let closed = render(Lang::English, || {
        let open = RwSignal::new(false);
        view! {
            <Disclosure title="Sets" heading=4 count=3_u32 bind=open>
                <p>"x"</p>
            </Disclosure>
        }
    });
    assert!(!closed.contains(" open"), "{closed}");
    assert!(
        closed.contains(r#"<summary><h4>Sets</h4><span class="badge">3</span></summary>"#),
        "{closed}"
    );
    // A level outside 2 to 6 is 2.
    let level = render(Lang::English, || {
        view! {
            <Disclosure title="T" heading=9>
                <p>"x"</p>
            </Disclosure>
        }
    });
    assert!(level.contains("<summary><h2>T</h2>"), "{level}");
}

// ---- table -----------------------------------------------------------------------------------

#[test]
fn a_table_has_footer_rows() {
    check("widgets/table-footer", || {
        view! {
            <DataTable
                caption="Nutrition"
                columns=plain_columns()
                rows=nutrients()
                footer=vec![Nutrient { name: "Total", grams: 20.0 }]
            />
        }
    });
}

#[test]
fn a_table_row_takes_a_class_from_the_row() {
    check("widgets/table-row-class", || {
        view! {
            <DataTable
                caption="Nutrition"
                columns=plain_columns()
                rows=nutrients()
                row_class=Callback::new(|n: Nutrient| {
                    if n.name == "Fat" { "muted".to_string() } else { String::new() }
                })
            />
        }
    });
}

#[test]
fn a_stacked_table_labels_every_cell_and_keeps_its_roles() {
    check("widgets/table-stacked", || {
        view! {
            <DataTable caption="Nutrition" columns=plain_columns() rows=nutrients() stacked=true />
        }
    });
    // Sorted and without rows: the sort and the empty line keep their markup, with roles.
    let sorted = render(Lang::English, || {
        view! {
            <DataTable
                caption="Nutrition"
                columns=sortable_columns()
                rows=no_rows()
                sort=(1, SortDir::Descending)
                stacked=true
            />
        }
    });
    assert!(
        sorted.contains(r#"aria-sort="descending""#) && sorted.contains(r#"role="columnheader""#),
        "{sorted}"
    );
    assert!(
        aba_contract::norm(&sorted).contains(r#"<td class="table-empty" colspan="2" role="cell">"#),
        "{sorted}"
    );
}

// ---- notice ----------------------------------------------------------------------------------

#[test]
fn a_flash_notice_has_its_class() {
    check("widgets/notice-flash", || {
        view! { <Notice kind=NoticeKind::Ok text="Saved." announce=true flash=true /> }
    });
}

#[test]
fn an_info_notice_draws_the_info_icon() {
    check("widgets/notice-info", || {
        view! { <Notice kind=NoticeKind::Info text="Notes sit in the page." /> }
    });
}

// ---- avatar and image ------------------------------------------------------------------------

/// A picture: the fixtures take any address.
const PICTURE: &str = "/img/kai.png";

#[test]
fn an_avatar_can_fill_its_box() {
    check("widgets/avatar-fill", || {
        view! { <Avatar name="Kai Muster" src=PICTURE size=AvatarSize::Fill /> }
    });
    let initials = render(Lang::English, || {
        view! { <Avatar name="Kai Muster" size=AvatarSize::Fill /> }
    });
    assert!(initials.contains(r#"class="avatar fill""#), "{initials}");
}

#[test]
fn an_avatar_can_show_the_whole_picture() {
    check("widgets/avatar-whole", || {
        view! { <Avatar name="Kai Muster" src=PICTURE size=AvatarSize::XLarge whole=true /> }
    });
    // Without a picture the initials keep their circle: `whole` is for the picture.
    let initials = render(Lang::English, || {
        view! { <Avatar name="Kai Muster" size=AvatarSize::XLarge whole=true /> }
    });
    assert!(
        initials.contains(r#"class="avatar xlarge""#) && !initials.contains("whole"),
        "{initials}"
    );
}

#[test]
fn a_cropped_avatar_frames_its_picture_and_has_no_style_on_the_host() {
    check("widgets/avatar-crop", || {
        let crop = RwSignal::new(AvatarCrop::new(50.0, 25.0, 1.7));
        view! { <Avatar name="Kai Muster" src=PICTURE size=AvatarSize::Large crop=crop /> }
    });
    let decorative = render(Lang::English, || {
        view! {
            <Avatar name="Kai Muster" src=PICTURE decorative=true crop=AvatarCrop::CENTRE />
        }
    });
    assert!(
        decorative.contains(r#"aria-hidden="true""#) && !decorative.contains("aria-label"),
        "{decorative}"
    );
}

#[test]
fn a_coloured_avatar_writes_no_style_attribute() {
    // The colour goes through CSSOM in the browser (the CSP refuses a style attribute): on the
    // host the markup is that of an avatar without one (`render` checks the CSP).
    for (with, without) in [
        (
            render(Lang::English, || {
                view! { <Avatar name="Kai Muster" colour="#7a3e9d" /> }
            }),
            render(Lang::English, || view! { <Avatar name="Kai Muster" /> }),
        ),
        (
            render(Lang::English, || {
                view! { <Avatar name="Kai Muster" src=PICTURE colour="#7a3e9d" /> }
            }),
            render(
                Lang::English,
                || view! { <Avatar name="Kai Muster" src=PICTURE /> },
            ),
        ),
    ] {
        assert!(!with.contains("style"), "{with}");
        assert_eq!(aba_contract::norm(&with), aba_contract::norm(&without));
    }
}

#[test]
fn an_image_fills_a_framed_parent() {
    check("widgets/image-fill", || {
        view! { <ImageWithFallback src="/img/soup.jpg" alt="Tomato soup" fill=true /> }
    });
    check("widgets/image-fallback-fill", || {
        let failed = RwSignal::new(true);
        view! {
            <ImageWithFallback src="/img/soup.jpg" alt="Tomato soup" fill=true failed=failed />
        }
    });
}

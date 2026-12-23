//! The markup contract of what
//! 0.5.0 adds to the widgets (rows, disclosure, table, notice, avatar and image):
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
    "widgets/chips-icons",
    "widgets/chips-icons-only",
    "widgets/image-fallback-fill",
    "widgets/image-fallback-icon",
    "widgets/image-fill",
    "widgets/notice-flash",
    "widgets/notice-info",
    "widgets/row-button",
    "widgets/row-lead",
    "widgets/row-link",
    "widgets/row-link-external",
    "widgets/row-list-actions",
    "widgets/row-list-current",
    "widgets/fact-list",
    "widgets/row-list-quiet",
    "widgets/row-tone",
    "widgets/tooltip",
    "widgets/tooltip-below",
    "widgets/tooltip-focusable",
    "widgets/table-fixed",
    "widgets/table-footer",
    "widgets/table-hidden-caption",
    "widgets/table-row-class",
    "widgets/table-row-header",
    "widgets/table-signed",
    "widgets/table-span",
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

const THUMB: &str = "/thumb.png";

fn thumb() -> impl IntoView {
    view! { <img src=THUMB alt="" width="40" height="40" /> }
}

#[test]
fn a_row_has_a_picture_before_its_title() {
    check("widgets/row-lead", || {
        view! {
            <RowList>
                <Row title="Bench press" meta="3 sets" value="45" lead=thumb />
                <Row title="Plank" lead=thumb />
            </RowList>
        }
    });
}

#[test]
fn a_row_with_a_link_is_one_link_as_a_whole() {
    check("widgets/row-link", || {
        view! {
            <RowList>
                <Row
                    title="Bench press"
                    meta="3 sets"
                    value="45"
                    lead=thumb
                    link="/exercises/7"
                    actions=|| view! { <Button label="Edit" /> }
                />
                <Row title="Plank" link="/exercises/8" />
            </RowList>
        }
    });
}

#[test]
fn a_row_link_to_another_place_opens_a_new_tab_and_says_so_in_both_languages() {
    let build = || {
        view! {
            <RowList>
                <Row title="Guide" meta="Another site" link="https://example.org/guide" external=true />
            </RowList>
        }
    };
    let html = check("widgets/row-link-external", build);
    assert!(html.contains(r#"target="_blank""#), "{html}");
    let german = render(Lang::German, build);
    assert!(german.contains("(öffnet in einem neuen Tab)"), "{german}");
    assert!(!german.contains("opens in a new tab"), "{german}");
}

#[test]
fn a_row_with_a_click_is_one_button_and_a_link_beats_the_title_link() {
    check("widgets/row-button", || {
        view! {
            <RowList>
                <Row
                    title="Open the log"
                    meta="Last week"
                    value="12"
                    lead=thumb
                    on_click=Callback::new(|()| {})
                />
            </RowList>
        }
    });
    // With a link and a click the link stays a link (the click runs on the way); the title link
    // of `href` gives way, since a link may not hold a link.
    let both = render(Lang::English, || {
        view! {
            <Row
                title="Plank"
                href="/title"
                link="/row"
                on_click=Callback::new(|()| {})
            />
        }
    });
    assert!(
        both.contains(r#"<a href="/row" class="row-main">"#),
        "{both}"
    );
    assert!(!both.contains("/title"), "{both}");
    assert!(!both.contains("<button"), "{both}");
    // A plain row keeps its div and its title link.
    let plain = render(
        Lang::English,
        || view! { <Row title="Plank" href="/plank" /> },
    );
    assert!(plain.contains(r#"<div class="row-main">"#), "{plain}");
    assert!(plain.contains(r#"<a href="/plank">Plank</a>"#), "{plain}");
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
    // (Without the markers Leptos leaves where nothing is drawn.)
    let closed = closed.replace("<!>", "");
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

#[derive(Clone, Copy)]
struct Field {
    name: &'static str,
    value: &'static str,
    state: &'static str,
    anchor: &'static str,
}

#[test]
fn a_table_with_widths_has_a_fixed_layout_and_cells_on_one_line() {
    check("widgets/table-fixed", || {
        let columns = vec![
            Column::text("Name", |f: &Field| f.name.to_string())
                .row_header()
                .one_line(),
            Column::text("Value", |f: &Field| f.value.to_string())
                .numeric()
                .width_chars(9)
                .one_line(),
            Column::text("State", |f: &Field| f.state.to_string())
                .width_chars(8)
                .one_line(),
            Column::new("Record", |f: &Field| {
                let anchor = f.anchor;
                view! { <a href=anchor>"Open"</a> }.into_any()
            })
            .width_chars(6)
            .one_line(),
        ];
        let rows = vec![
            Field {
                name: "Tank pressure",
                value: "21.4",
                state: "ok",
                anchor: "#tank",
            },
            Field {
                name: "Valve \"A\" & seal",
                value: "3",
                state: "",
                anchor: "#valve",
            },
        ];
        view! { <DataTable caption="Fields" columns=columns rows=rows /> }
    });
}

#[test]
fn a_table_without_widths_has_no_columns_of_its_own_and_one_line_alone_is_no_fixed_layout() {
    let html = render(Lang::English, || {
        let columns = vec![Column::text("Name", |f: &&'static str| f.to_string()).one_line()];
        view! { <DataTable caption="Names" columns=columns rows=vec!["a"] /> }
    });
    assert!(
        html.contains(r#"class="one-line""#) && html.contains(r#"title="a""#),
        "{html}"
    );
    assert!(
        !html.contains("colgroup") && !html.contains("fixed") && !html.contains("least-"),
        "{html}"
    );
}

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

#[derive(Clone)]
struct Bot {
    name: &'static str,
    trades: u32,
    win: &'static str,
    reference: bool,
}

#[test]
fn a_table_cell_can_span_the_columns_after_it() {
    check("widgets/table-span", || {
        let columns = vec![
            Column::text("Name", |b: &Bot| b.name.to_string()),
            Column::text("Trades", |b: &Bot| {
                if b.reference {
                    "no trades".to_string()
                } else {
                    b.trades.to_string()
                }
            })
            .numeric()
            .span_when(2, |b: &Bot| b.reference),
            Column::text("Win", |b: &Bot| b.win.to_string()).numeric(),
        ];
        let rows = vec![
            Bot {
                name: "Alpha",
                trades: 12,
                win: "58 %",
                reference: false,
            },
            Bot {
                name: "Reference",
                trades: 0,
                win: "",
                reference: true,
            },
        ];
        view! { <DataTable caption="Bots" columns=columns rows=rows /> }
    });
    // A span wider than the table is cut at the last column; a span of 0 is 1.
    let html = render(Lang::English, || {
        let columns = vec![
            Column::text("A", |_: &Bot| "a".to_string()).span_when(0, |_| true),
            Column::text("B", |_: &Bot| "b".to_string()).span_when(9, |_| true),
            Column::text("C", |_: &Bot| "c".to_string()),
        ];
        let rows = vec![Bot {
            name: "x",
            trades: 0,
            win: "",
            reference: false,
        }];
        view! { <DataTable caption="Bots" columns=columns rows=rows /> }
    });
    let html = aba_contract::norm(&html);
    assert!(html.contains(r#"<td colspan="2">b</td>"#), "{html}");
    assert!(!html.contains(">c<"), "{html}");
}

#[test]
fn a_row_header_column_writes_th_scope_row() {
    check("widgets/table-row-header", || {
        let columns = vec![
            Column::text("Day", |r: &(&'static str, u32)| r.0.to_string()).row_header(),
            Column::text("Minutes", |r: &(&'static str, u32)| r.1.to_string()).numeric(),
        ];
        view! {
            <DataTable
                caption="Training"
                columns=columns
                rows=vec![("Monday", 45), ("Tuesday", 30)]
                footer=vec![("Total", 75)]
            />
        }
    });
    // Stacked: the row header keeps its role and its label.
    let html = render(Lang::English, || {
        let columns =
            vec![Column::text("Day", |r: &(&'static str, u32)| r.0.to_string()).row_header()];
        view! { <DataTable caption="T" columns=columns rows=vec![("Monday", 1)] stacked=true /> }
    });
    let html = aba_contract::norm(&html);
    assert!(
        html.contains(r#"<th data-label="Day" role="rowheader" scope="row">Monday</th>"#),
        "{html}"
    );
}

#[test]
fn a_signed_column_takes_the_tone_of_its_cell() {
    check("widgets/table-signed", || {
        let columns = vec![
            Column::text(
                "Name",
                |r: &(&'static str, &'static str, Option<CellTone>)| r.0.to_string(),
            ),
            Column::text(
                "Change",
                |r: &(&'static str, &'static str, Option<CellTone>)| r.1.to_string(),
            )
            .numeric()
            .signed(|r| r.2),
        ];
        let rows = vec![
            ("Alpha", "+2.1 %", Some(CellTone::Up)),
            ("Beta", "\u{2212}0.4 %", Some(CellTone::Down)),
            ("Gamma", "0.0 %", Some(CellTone::Flat)),
            ("Delta", "n/a", None),
        ];
        view! { <DataTable caption="Returns" columns=columns rows=rows /> }
    });
}

#[test]
fn a_hidden_caption_keeps_naming_the_frame() {
    check("widgets/table-hidden-caption", || {
        let rows: Vec<Nutrient> = nutrients().into_iter().take(1).collect();
        view! { <DataTable caption="Nutrition" columns=plain_columns() rows=rows hide_caption=true /> }
    });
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

// ---- 0.8.0: tooltip, facts and the tone of a row ------------------------------------------

#[test]
fn a_tooltip_on_a_control_and_on_text() {
    let tip = || "Needs about 20 minutes";
    check("widgets/tooltip", || {
        view! {
            <Tooltip tip=tip>
                <button class="btn" type="button">"Details"</button>
            </Tooltip>
        }
    });
    check("widgets/tooltip-focusable", || {
        view! {
            <Tooltip tip=tip focusable=true>
                "Quick"
            </Tooltip>
        }
    });
    check("widgets/tooltip-below", || {
        let facts = Signal::derive(|| vec![Fact::new("Easy")]);
        view! {
            <Tooltip tip=move || view! { <FactList facts=facts /> } place=TipPlace::Below focusable=true>
                "Level"
            </Tooltip>
        }
    });
    // The app's class goes on the anchor; the tip stays hidden on the host.
    let html = render(Lang::English, || {
        view! {
            <Tooltip tip=tip class="muted">
                "x"
            </Tooltip>
        }
    });
    assert!(html.contains(r#"class="tip-anchor muted""#), "{html}");
    assert!(!html.contains("hidden"), "{html}");
}

#[test]
fn a_list_of_facts_with_every_tone() {
    check("widgets/fact-list", || {
        let facts = Signal::derive(|| {
            vec![
                Fact::new("25 min").icon(Icon::Clock).label("Time"),
                Fact::new("Easy").label("Effort").tone(BadgeKind::Ok),
                Fact::new("Spicy").tone(BadgeKind::Warn),
                Fact::new("Raw egg").tone(BadgeKind::Danger),
                Fact::new("Keeps 3 days").tone(BadgeKind::Info),
            ]
        });
        view! { <FactList facts=facts /> }
    });
}

#[test]
fn a_tinted_row() {
    check("widgets/row-tone", || {
        view! {
            <RowList>
                <Row title="Monday" meta="On plan" value="45 min" tone=BadgeKind::Ok />
                <Row title="Tuesday" value="30 min" tone=BadgeKind::Warn />
                <Row title="Wednesday" value="0 min" quiet=true tone=BadgeKind::Danger />
                <Row title="Thursday" value="20 min" tone=BadgeKind::Info />
                <Row title="Friday" value="30 min" tone=BadgeKind::Default />
            </RowList>
        }
    });
    // A tone that follows a signal.
    let html = render(Lang::English, || {
        let tone = RwSignal::new(Some(BadgeKind::Danger));
        view! { <Row title="Monday" tone=tone /> }
    });
    assert!(html.contains(r#"class="row tone-danger""#), "{html}");
}

// ---- 0.8.0: browse widgets (icon chips, the fallback icon) ----------------------------------

#[test]
fn check_chips_with_icons_and_icon_only() {
    let options = || {
        vec![
            ("veg".to_string(), "Vegetarian".to_string()),
            ("quick".to_string(), "Quick".to_string()),
        ]
    };
    let pick = Callback::new(|key: String| {
        if key == "veg" {
            Icon::Check
        } else {
            Icon::Clock
        }
    });
    check("widgets/chips-icons", || {
        let on = RwSignal::new(vec!["veg".to_string()]);
        view! { <CheckChips label="Diet" name="diet" bind=on options=options() option_icon=pick /> }
    });
    check("widgets/chips-icons-only", || {
        let on = RwSignal::new(vec!["veg".to_string()]);
        view! {
            <CheckChips
                label="Diet"
                name="diet"
                bind=on
                options=options()
                option_icon=pick
                icons_only=true
                option_title=Callback::new(|key: String| if key == "quick" { "Under 30 minutes".to_string() } else { String::new() })
            />
        }
    });
}

#[test]
fn a_missing_picture_can_show_another_icon() {
    check("widgets/image-fallback-icon", || {
        let failed = RwSignal::new(true);
        view! { <ImageWithFallback src="/img/leek.webp" alt="Leek" failed=failed fallback_icon=Icon::Clock /> }
    });
}

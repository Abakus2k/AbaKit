//! What 0.11.0 adds to rows, disclosures, tiles and the data widgets: a block in a row, the line
//! under a disclosure's title, a card without a cover, a Stat that is a link or a button, the
//! colour key and two fields side by side. Fixtures in tests/contract/widgets/ and
//! `data/stat-link`; the maud twins compare them too (tests/contract_maud/v0110_rows.rs).

use super::*;

pub(super) const TESTED: &[&str] = &[
    "widgets/row-body",
    "widgets/disclosure-line",
    "widgets/tile-detailed",
    "widgets/stat-button",
    "widgets/color-key",
    "widgets/field-pair",
];

/// The fixtures of the data folder this file compares.
pub(super) const DATA_TESTED: &[&str] = &["data/stat-link"];

fn spark() -> impl IntoView {
    view! {
        <svg viewBox="0 0 10 4" aria-hidden="true" focusable="false">
            <path d="M0 4L10 0"></path>
        </svg>
    }
}

#[test]
fn a_row_takes_a_block_between_the_title_and_the_second_line() {
    check("widgets/row-body", || {
        view! {
            <RowList>
                <Row
                    title="Read more"
                    meta="Ends in June"
                    value="40 %"
                    link="/goals/1"
                    lead=|| view! { <img src="/thumb.png" alt="" width="40" height="40" /> }
                    body=|| view! { <p>"Twelve of thirty"</p> }
                />
                <Row title="Sleep early" body=|| view! { <p>"Four nights"</p> } />
            </RowList>
        }
    });
}

#[test]
fn only_a_row_that_is_one_target_is_described_by_its_value() {
    // A plain row and a row without anything to say keep their markup.
    let html = render(Lang::English, || {
        view! {
            <RowList>
                <Row title="Monday" value="45" />
                <Row title="Tuesday" value="" link="/t" />
                <Row title="Wednesday" link="/w" />
            </RowList>
        }
    });
    assert!(!html.contains("aria-describedby"), "{html}");
    assert!(!html.contains(" id="), "{html}");
}

#[test]
fn a_disclosure_has_a_line_under_its_title() {
    check("widgets/disclosure-line", || {
        view! {
            <Disclosure
                title="Nutrients"
                heading=3
                count=3_u32
                summary_line="2 too little, 1 too much"
            >
                <p>"Per serving."</p>
            </Disclosure>
        }
    });
    // An empty line is no line.
    let none = render(Lang::English, || {
        view! {
            <Disclosure title="T" summary_line="">
                <p>"x"</p>
            </Disclosure>
        }
    });
    let none = none.replace("<!>", "");
    assert!(none.contains("<summary>T</summary>"), "{none}");
}

#[test]
fn a_tile_with_more_is_a_card_that_is_one_link() {
    check("widgets/tile-detailed", || {
        view! {
            <Tiles>
                <Tile
                    name="Water, H2O"
                    about="12 cards"
                    href="/packs/1"
                    heading=3
                    label_view=|| view! { "Water, H" <sub>"2"</sub> "O" }
                    badges=|| view! { <Badge>"New"</Badge> }
                >
                    <p>"Boils at 100 degrees."</p>
                </Tile>
                <Tile name="Gases" about="Planned" planned=true heading=3 />
            </Tiles>
        }
    });
}

#[test]
fn a_stat_with_a_target_is_a_link_or_a_button() {
    check("data/stat-link", || {
        view! {
            <Stat
                label="Waiting for you"
                value="3"
                note="since Monday"
                href="/tasks"
                delta=|| view! { <span class="delta up">"+2"</span> }
                spark=spark
            />
        }
    });
    check("widgets/stat-button", || {
        view! { <Stat label="Best streak" value="12" on_click=Callback::new(|()| {}) /> }
    });
    // With both, the link: the callback runs before it is followed.
    let both = render(Lang::English, || {
        view! { <Stat label="A" value="1" href="/a" on_click=Callback::new(|()| {}) /> }
    });
    assert!(
        both.starts_with("<a ") && !both.contains("<button"),
        "{both}"
    );
}

#[test]
fn a_colour_key_lists_swatches_and_their_texts() {
    check("widgets/color-key", || {
        view! {
            <ColorKey
                label="Key"
                entries=vec![
                    KeyEntry::new("Done", KeyColor::Series(aba_ui::geometry::Slot::nth(0))),
                    KeyEntry::new("Planned", KeyColor::Series(aba_ui::geometry::Slot::nth(0)))
                        .dashed(),
                    KeyEntry::new("Missed", KeyColor::Danger).outline(),
                ]
            />
        }
    });
}

#[test]
fn two_fields_stand_in_a_pair() {
    check("widgets/field-pair", || {
        view! {
            <FieldPair>
                <div class="field-group">
                    <label class="field">"From"</label>
                </div>
                <div class="field-group">
                    <label class="field">"To"</label>
                </div>
            </FieldPair>
        }
    });
}

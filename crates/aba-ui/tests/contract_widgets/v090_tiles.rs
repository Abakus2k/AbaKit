//! The markup contract of what 0.9.0 adds for avatars, tiles and rows: a lazy avatar, the two
//! small sizes, the avatar stack, a card with a cover, the key and value list and the icon at the
//! end of a row's value. Each state is rendered on the host and compared with its fixture in
//! tests/contract/widgets/; the maud twins compare the same files (tests/contract_maud/v090_tiles.rs).
//! Start with `use super::*;` to get `check`, `render`, `text`, `aba_ui::*` and `leptos::prelude::*`.

use super::*;

/// Every fixture of tests/contract/widgets/ this file compares (`widgets/<name>`).
pub(super) const TESTED: &[&str] = &[
    "widgets/avatar-lazy",
    "widgets/avatar-small-sizes",
    "widgets/avatar-stack",
    "widgets/cover-tile",
    "widgets/cover-tile-portrait",
    "widgets/key-value",
    "widgets/key-value-columns",
    "widgets/row-end-icon",
];

/// A picture: the fixtures take any address.
const PICTURE: &str = "/img/kai.png";

// ---- avatars ----------------------------------------------------------------------------------

#[test]
fn a_lazy_avatar_writes_loading_and_decoding_and_only_on_a_picture() {
    check("widgets/avatar-lazy", || {
        view! { <Avatar name="Kai Muster" src=PICTURE size=AvatarSize::Large lazy=true /> }
    });
    // Without `lazy` nothing is written.
    let eager = render(Lang::English, || {
        view! { <Avatar name="Kai Muster" src=PICTURE /> }
    });
    assert!(
        !eager.contains("loading") && !eager.contains("decoding"),
        "{eager}"
    );
    // Initials draw no picture, so nothing to load.
    let initials = render(Lang::English, || {
        view! { <Avatar name="Kai Muster" lazy=true /> }
    });
    assert!(!initials.contains("loading"), "{initials}");
    // The picture in a crop's frame is lazy too.
    let cropped = render(Lang::English, || {
        view! { <Avatar name="Kai Muster" src=PICTURE crop=AvatarCrop::CENTRE lazy=true /> }
    });
    assert!(
        cropped.contains(r#"loading="lazy""#) && cropped.contains(r#"decoding="async""#),
        "{cropped}"
    );
}

#[test]
fn the_two_small_sizes_have_their_classes_and_pixels() {
    check("widgets/avatar-small-sizes", || {
        view! {
            <Avatar name="Kai Muster" size=AvatarSize::XSmall />
            <Avatar name="Kai Muster" size=AvatarSize::Compact />
            <Avatar name="Kai Muster" src=PICTURE size=AvatarSize::XSmall />
            <Avatar name="Kai Muster" src=PICTURE size=AvatarSize::Compact />
        }
    });
}

#[test]
fn an_avatar_stack_overlaps_its_faces_and_counts_the_rest_in_both_languages() {
    check("widgets/avatar-stack", || {
        view! {
            <AvatarStack label="Anna, Ben and 2 more" more=2 size=AvatarSize::Small>
                <Avatar name="Anna" size=AvatarSize::Small decorative=true />
                <Avatar name="Ben" size=AvatarSize::Small decorative=true />
            </AvatarStack>
            <AvatarStack>
                <Avatar name="Kai Muster" />
            </AvatarStack>
        }
    });
    // No counter without people left out, and the counter speaks the page's language.
    let none = render(Lang::English, || {
        view! { <AvatarStack more=0><Avatar name="Kai Muster" /></AvatarStack> }
    });
    assert!(!none.contains("avatar-more"), "{none}");
    let german = render(Lang::German, || {
        view! { <AvatarStack more=3><Avatar name="Kai Muster" /></AvatarStack> }
    });
    assert!(german.contains(r#"aria-label="3 weitere""#), "{german}");
    assert!(german.contains("+3"), "{german}");
}

// ---- cards with a cover -----------------------------------------------------------------------

#[test]
fn upright_covers_match_their_fixture() {
    check("widgets/cover-tile-portrait", || {
        view! {
            <CoverTiles label="People" shape=CoverShape::Portrait>
                <CoverTile
                    href="/cards/7"
                    title="Mira"
                    cover=|| view! { <Avatar name="Mira" size=AvatarSize::Fill decorative=true /> }
                />
            </CoverTiles>
        }
    });
}

#[test]
fn a_card_with_a_cover_is_one_link_with_a_body() {
    check("widgets/cover-tile", || {
        view! {
            <CoverTiles>
                <CoverTile
                    href="/cards/7"
                    title="Mira"
                    about="Ranger of the north road"
                    cover=|| view! { <Avatar name="Mira" size=AvatarSize::Fill decorative=true /> }
                    badges=|| {
                        view! {
                            <Badge>"Elf"</Badge>
                            <Badge kind=BadgeKind::Ok>"Level 3"</Badge>
                        }
                    }
                />
                <CoverTile
                    href="/cards/8"
                    title="Bo"
                    cover=|| view! { <Avatar name="Bo" size=AvatarSize::Fill decorative=true /> }
                />
            </CoverTiles>
        }
    });
    // The tint is CSSOM: no style attribute on the host.
    let tinted = render(Lang::English, || {
        view! {
            <CoverTiles label="Library">
                <CoverTile
                    href="/cards/7"
                    title="Mira"
                    tint="#7a3e9d"
                    cover=|| view! { <Avatar name="Mira" size=AvatarSize::Fill decorative=true /> }
                />
            </CoverTiles>
        }
    });
    assert!(
        tinted.contains(r#"aria-label="Library""#) && !tinted.contains("style"),
        "{tinted}"
    );
}

// ---- key and value ----------------------------------------------------------------------------

fn pairs() -> Vec<(String, String)> {
    vec![
        (text("Strength"), text("12")),
        (text("Agility"), text("15")),
        (text("Wits"), text("9")),
    ]
}

#[test]
fn a_key_value_list_is_the_kits_own_dl_kv() {
    check("widgets/key-value", || {
        view! {
            <KeyValueList items=vec![(text("Age"), text("34")), (text("Home"), text("Kelm"))] />
        }
    });
}

#[test]
fn a_key_value_list_with_columns_is_a_grid() {
    check("widgets/key-value-columns", || {
        view! { <KeyValueList items=pairs() columns=3 /> }
    });
    let class_of = |columns: u8| {
        render(Lang::English, move || {
            view! { <KeyValueList items=pairs() columns=columns /> }
        })
    };
    assert!(class_of(0).starts_with(r#"<dl class="kv">"#));
    assert!(class_of(1).starts_with(r#"<dl class="kv">"#));
    assert!(class_of(2).starts_with(r#"<dl class="kv cols-2">"#));
    assert!(class_of(9).starts_with(r#"<dl class="kv cols-4">"#));
}

// ---- a row's end icon -------------------------------------------------------------------------

#[test]
fn a_row_can_end_with_an_icon_inside_its_value() {
    check("widgets/row-end-icon", || {
        view! {
            <RowList>
                <Row
                    title="Tomato"
                    link="/ingredients/1"
                    tone=BadgeKind::Ok
                    end_icon=Icon::Heart
                    end_label="Liked"
                />
                <Row
                    title="Olive"
                    link="/ingredients/2"
                    value="3 g"
                    end_icon=Icon::Minus
                    end_label="Not wanted"
                />
                <Row title="Anchovy" end_icon=Icon::Close />
            </RowList>
        }
    });
    // A label without an icon says nothing, and a row without either has no value at all.
    let plain = render(Lang::English, || {
        view! { <Row title="Basil" end_label="Liked" /> }
    });
    assert!(
        !plain.contains("row-value") && !plain.contains("Liked"),
        "{plain}"
    );
}

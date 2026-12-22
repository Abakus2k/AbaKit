//! The maud twins of 0.9.0 for avatars, cards with a cover, the key and value list and a row's end
//! icon, each against the fixture its aba-ui twin matches (tests/contract/widgets/), the CSP and
//! the stylesheet. Start with `use super::*;` to get `check` and `EN`.

use super::*;

use aba_kit::ui::{
    Avatar, AvatarSize, AvatarStack, CoverShape, CoverTile, cover_tiles, cover_tiles_shaped,
    key_value_list,
};

/// Every fixture this file compares, as `<folder>/<name>`.
pub(super) const TESTED: &[&str] = &[
    "widgets/avatar-fill",
    "widgets/avatar-image",
    "widgets/avatar-initials",
    "widgets/avatar-whole",
    "widgets/avatar-lazy",
    "widgets/avatar-small-sizes",
    "widgets/avatar-stack",
    "widgets/cover-tile",
    "widgets/cover-tile-portrait",
    "widgets/key-value",
    "widgets/key-value-columns",
    "widgets/row-end-icon",
];

#[test]
fn a_lazy_avatar_matches_its_fixture_and_the_older_ones() {
    check(
        "widgets/avatar-lazy",
        Avatar::new("Kai Muster")
            .src("/img/kai.png")
            .size(AvatarSize::Large)
            .lazy()
            .render(),
    );
    // The avatars of 0.4 and 0.5 (no crop, no colour: both are CSSOM).
    check(
        "widgets/avatar-initials",
        Avatar::new("Kai Muster").render(),
    );
    check(
        "widgets/avatar-image",
        Avatar::new("Kai Muster").src("/img/kai.png").render(),
    );
    check(
        "widgets/avatar-fill",
        Avatar::new("Kai Muster")
            .src("/img/kai.png")
            .size(AvatarSize::Fill)
            .render(),
    );
    check(
        "widgets/avatar-whole",
        Avatar::new("Kai Muster")
            .src("/img/kai.png")
            .size(AvatarSize::XLarge)
            .whole()
            .render(),
    );
    // Eager by default; initials write no loading.
    let eager = Avatar::new("Kai Muster").src("/img/kai.png").render();
    assert!(!eager.into_string().contains("loading"));
    let initials = Avatar::new("Kai Muster").lazy().render().into_string();
    assert!(!initials.contains("loading"), "{initials}");
    // A decorative picture has an empty alt and a decorative one with initials is hidden.
    let decorative = Avatar::new("Kai Muster")
        .src("/x.png")
        .decorative()
        .render();
    assert!(decorative.into_string().contains(r#"alt="""#));
}

#[test]
fn the_two_small_sizes_match_their_fixture() {
    check(
        "widgets/avatar-small-sizes",
        html! {
            (Avatar::new("Kai Muster").size(AvatarSize::XSmall))
            (Avatar::new("Kai Muster").size(AvatarSize::Compact))
            (Avatar::new("Kai Muster").src("/img/kai.png").size(AvatarSize::XSmall))
            (Avatar::new("Kai Muster").src("/img/kai.png").size(AvatarSize::Compact))
        },
    );
}

#[test]
fn an_avatar_stack_matches_its_fixture_and_speaks_german() {
    check(
        "widgets/avatar-stack",
        html! {
            (AvatarStack::new(EN)
                .label("Anna, Ben and 2 more")
                .size(AvatarSize::Small)
                .face(Avatar::new("Anna").size(AvatarSize::Small).decorative())
                .face(Avatar::new("Ben").size(AvatarSize::Small).decorative())
                .more(2))
            (AvatarStack::new(EN).face(Avatar::new("Kai Muster")))
        },
    );
    let german = AvatarStack::new(Lang::German)
        .face(Avatar::new("Kai Muster"))
        .more(3)
        .render()
        .into_string();
    assert!(german.contains(r#"aria-label="3 weitere""#), "{german}");
    let none = AvatarStack::new(EN)
        .face(Avatar::new("Kai Muster"))
        .render()
        .into_string();
    assert!(!none.contains("avatar-more"), "{none}");
}

#[test]
fn upright_covers_match_their_fixture() {
    check(
        "widgets/cover-tile-portrait",
        cover_tiles_shaped(
            CoverShape::Portrait,
            Some("People"),
            [CoverTile::new(
                "Mira",
                "/cards/7",
                Avatar::new("Mira").size(AvatarSize::Fill).decorative(),
            )],
        ),
    );
}

#[test]
fn cards_with_a_cover_match_their_fixture() {
    check(
        "widgets/cover-tile",
        cover_tiles([
            CoverTile::new(
                "Mira",
                "/cards/7",
                Avatar::new("Mira").size(AvatarSize::Fill).decorative(),
            )
            .about("Ranger of the north road")
            .badges(html! {
                (badge(BadgeKind::Neutral, None, "Elf"))
                (badge(BadgeKind::Ok, None, "Level 3"))
            }),
            CoverTile::new(
                "Bo",
                "/cards/8",
                Avatar::new("Bo").size(AvatarSize::Fill).decorative(),
            ),
        ]),
    );
}

#[test]
fn a_key_value_list_matches_its_fixtures() {
    check(
        "widgets/key-value",
        key_value_list([("Age", "34"), ("Home", "Kelm")], 1),
    );
    let pairs = [("Strength", "12"), ("Agility", "15"), ("Wits", "9")];
    check("widgets/key-value-columns", key_value_list(pairs, 3));
    for (columns, class) in [
        (0, r#"<dl class="kv">"#),
        (2, r#"<dl class="kv cols-2">"#),
        (7, r#"<dl class="kv cols-4">"#),
    ] {
        let list = key_value_list(pairs, columns).into_string();
        assert!(list.starts_with(class), "{list}");
    }
}

#[test]
fn a_row_with_an_end_icon_matches_its_fixture() {
    check(
        "widgets/row-end-icon",
        rows([
            Row::titled("Tomato")
                .link("/ingredients/1")
                .tone(BadgeKind::Ok)
                .end_icon(Icon::Heart, "Liked"),
            Row::new("Olive", "3 g")
                .link("/ingredients/2")
                .end_icon(Icon::Minus, "Not wanted"),
            Row::titled("Anchovy").end_icon(Icon::Close, ""),
        ]),
    );
}

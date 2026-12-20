//! The gallery pages of 0.9.0 for avatars, tiles and rows: the two small avatar sizes, a lazy
//! grid of portraits and the avatar stack, cards with a cover, the key and value list, and the
//! icon at the end of a row's value. `pages(area)` returns the pages this file adds to `area`;
//! `mod.rs` appends them to the area's own pages.

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Widgets => vec![
            PageDef {
                slug: "avatar-faces",
                title: "Avatars: small sizes, lazy pictures, the stack",
                about: "0.9.0: 24 and 36 px faces, loading=lazy on a grid of portraits, overlapping faces with a +n counter.",
                frame: Frame::Gallery,
                view: avatar_faces,
            },
            PageDef {
                slug: "cover-tiles",
                title: "Cards with a cover",
                about: "0.9.0: a grid of link cards: a cover, a title, a short line and badges.",
                frame: Frame::Gallery,
                view: cover_tiles,
            },
            PageDef {
                slug: "key-value",
                title: "Key and value list",
                about: "0.9.0: a definition list of label and value pairs, in one column or a grid.",
                frame: Frame::Gallery,
                view: key_value,
            },
            PageDef {
                slug: "row-end-icon",
                title: "Rows with an icon at the end of the value",
                about: "0.9.0: the icon sits inside the value, so the row's one link covers it.",
                frame: Frame::Gallery,
                view: row_end_icon,
            },
        ],
        _ => Vec::new(),
    }
}

/// A picture that loads: an inline SVG as a `data:` URL (the CSP allows `data:` images), 4:3.
const PICTURE: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='320' height='240' viewBox='0 0 320 240'%3E%3Crect width='320' height='240' fill='%23c9d8c5'/%3E%3Ccircle cx='160' cy='120' r='64' fill='%23d98f2b'/%3E%3C/svg%3E";

/// A picture that cannot be decoded: the browser fires the image's `error` event.
const BROKEN_PICTURE: &str = "data:image/png;base64,AAAA";

fn text(s: &str) -> String {
    s.to_string()
}

// ---- avatars ----------------------------------------------------------------------------------

fn avatar_faces() -> AnyView {
    let portraits = (1..=24)
        .map(|n| {
            view! {
                <li>
                    <Avatar
                        name=format!("Person {n}")
                        src=PICTURE
                        size=AvatarSize::Compact
                        lazy=true
                        decorative=true
                    />
                </li>
            }
        })
        .collect_view();
    view! {
        {state(
            "avatar-small-sizes",
            view! {
                <div class="btn-row">
                    <Avatar name="Kai Muster" size=AvatarSize::XSmall />
                    <Avatar name="Kai Muster" size=AvatarSize::Small />
                    <Avatar name="Kai Muster" size=AvatarSize::Compact />
                    <Avatar name="Kai Muster" />
                    <Avatar name="Kai Muster" src=PICTURE size=AvatarSize::XSmall />
                    <Avatar name="Kai Muster" src=PICTURE size=AvatarSize::Compact />
                </div>
            },
        )}
        {state(
            "avatar-lazy-grid",
            view! {
                <ul class="gallery-lazy-grid">{portraits}</ul>
                <Avatar name="Kai Muster" src=PICTURE size=AvatarSize::Large lazy=true />
                <Avatar name="Kai Muster" src=PICTURE size=AvatarSize::Large />
            },
        )}
        {state(
            "avatar-stack",
            view! {
                <div class="btn-row">
                    <AvatarStack label="Anna, Ben and 2 more" more=2 size=AvatarSize::Small>
                        <Avatar name="Anna" size=AvatarSize::Small decorative=true />
                        <Avatar name="Ben" src=PICTURE size=AvatarSize::Small decorative=true />
                    </AvatarStack>
                    <AvatarStack label="Anna, Ben and Cem">
                        <Avatar name="Anna" decorative=true />
                        <Avatar name="Ben" src=PICTURE decorative=true />
                        <Avatar name="Cem" decorative=true />
                    </AvatarStack>
                    <AvatarStack more=12 size=AvatarSize::XSmall>
                        <Avatar name="Anna" size=AvatarSize::XSmall />
                        <Avatar name="Ben" size=AvatarSize::XSmall />
                    </AvatarStack>
                </div>
            },
        )}
        {state(
            "avatar-stack-in-a-row",
            view! {
                <RowList label="Groups">
                    <Row
                        title="Hiking club"
                        meta="5 people"
                        link="#group"
                        lead=|| {
                            view! {
                                <AvatarStack more=3 size=AvatarSize::Compact>
                                    <Avatar name="Anna" size=AvatarSize::Compact decorative=true />
                                    <Avatar name="Ben" size=AvatarSize::Compact decorative=true />
                                </AvatarStack>
                            }
                        }
                    />
                </RowList>
            },
        )}
    }
    .into_any()
}

// ---- cards with a cover -----------------------------------------------------------------------

fn cover_tiles() -> AnyView {
    view! {
        {state(
            "cover-tiles",
            view! {
                <CoverTiles label="Library">
                    <CoverTile
                        href="#mira"
                        title="Mira"
                        about="Ranger of the north road"
                        cover=|| {
                            view! {
                                <Avatar
                                    name="Mira"
                                    src=PICTURE
                                    size=AvatarSize::Fill
                                    decorative=true
                                    lazy=true
                                />
                            }
                        }
                        badges=|| {
                            view! {
                                <Badge>"Elf"</Badge>
                                <Badge kind=BadgeKind::Ok>"Level 3"</Badge>
                                <Badge kind=BadgeKind::Warn>"Wounded"</Badge>
                                <Badge>"Archer"</Badge>
                                <Badge>"Scout"</Badge>
                                <Badge>"North"</Badge>
                            }
                        }
                    />
                    <CoverTile
                        href="#lou"
                        title="Lou Beispiel with a rather long name"
                        about="Colour behind the initials"
                        tint="#7a3e9d"
                        cover=|| {
                            view! {
                                <Avatar
                                    name="Lou Beispiel"
                                    colour="#7a3e9d"
                                    size=AvatarSize::Fill
                                    decorative=true
                                />
                            }
                        }
                    />
                    <CoverTile
                        href="#broken"
                        title="Broken picture"
                        about="The frame stays calm"
                        cover=|| {
                            view! { <ImageWithFallback src=BROKEN_PICTURE alt="" fill=true /> }
                        }
                        badges=|| view! { <Badge>"Missing"</Badge> }
                    />
                    <CoverTile
                        href="#photo"
                        title="A photo"
                        cover=|| view! { <ImageWithFallback src=PICTURE alt="" fill=true /> }
                    />
                </CoverTiles>
            },
        )}
    }
    .into_any()
}

// ---- key and value ----------------------------------------------------------------------------

fn key_value() -> AnyView {
    let pairs = || {
        vec![
            (text("Strength"), text("12")),
            (text("Agility"), text("15")),
            (text("Wits"), text("9")),
            (text("Home"), text("A village called Kelm-on-the-Water")),
            (text("Gold"), text("1.234,50 \u{20ac}")),
        ]
    };
    view! {
        {state("key-value-one", view! { <KeyValueList items=pairs() /> })}
        {state("key-value-columns-2", view! { <KeyValueList items=pairs() columns=2 /> })}
        {state("key-value-columns-3", view! { <KeyValueList items=pairs() columns=3 /> })}
        {state("key-value-columns-4", view! { <KeyValueList items=pairs() columns=4 /> })}
        {state(
            "key-value-in-a-card",
            view! {
                <section class="card">
                    <CardHead title="Details" />
                    <KeyValueList items=pairs() columns=2 />
                </section>
            },
        )}
    }
    .into_any()
}

// ---- a row's end icon -------------------------------------------------------------------------

fn row_end_icon() -> AnyView {
    view! {
        {state(
            "row-end-icon",
            view! {
                <RowList label="Ingredients">
                    <Row
                        title="Tomato"
                        meta="Liked"
                        link="#tomato"
                        tone=BadgeKind::Ok
                        end_icon=Icon::Heart
                        end_label="Liked"
                    />
                    <Row
                        title="Olive"
                        link="#olive"
                        value="3 g"
                        end_icon=Icon::Minus
                        end_label="Not wanted"
                    />
                    <Row
                        title="Anchovy"
                        link="#anchovy"
                        tone=BadgeKind::Danger
                        end_icon=Icon::Close
                        end_label="Never"
                    />
                    <Row
                        title="A row with a long name that has to wrap onto a second line at a small width"
                        link="#long"
                        end_icon=Icon::Heart
                        end_label="Liked"
                    />
                </RowList>
            },
        )}
    }
    .into_any()
}

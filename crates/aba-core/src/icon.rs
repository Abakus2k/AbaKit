//! One icon set: stroked line icons on a 24 px grid, drawn in `currentColor`. This module holds
//! the drawings (the `d` values of each icon's paths); aba-ui renders them as inline SVG
//! (`aba_ui::icon`) and aba-kit's maud twins render the same markup, so both sides draw the same
//! icon. aba-theme.css sizes them with `.icon` (20 px; 24 px in a navigation tab, 14 px in a
//! badge).
//!
//! Owner in the 0.4.0 wave: W1 (existing widgets), moved here from aba-ui's `icon.rs` unchanged; in
//! the 0.5.0 wave: choice (docs/conventions.md, section 13).
//!
//! Heart, star, check, close, warning, external, refresh, image and info follow Feather Icons
//! (<https://feathericons.com>); the others were drawn for the apps this set came from. The names
//! say what is drawn; [`Icon::Back`] is the long chevron of a "back" link (kept under its 0.3 name),
//! [`Icon::ChevronLeft`] the short one of a pager.
//!
//! Feather's licence (<https://github.com/feathericons/feather/blob/main/LICENSE>), as it asks to
//! be kept with copies of its drawings, its copyright line as it states it:
//!
//! > The MIT License (MIT)
//! >
//! > Copyright (c) 2013-2023 Cole Bemis
//! >
//! > Permission is hereby granted, free of charge, to any person obtaining a copy of this software
//! > and associated documentation files (the "Software"), to deal in the Software without
//! > restriction, including without limitation the rights to use, copy, modify, merge, publish,
//! > distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the
//! > Software is furnished to do so, subject to the following conditions:
//! >
//! > The above copyright notice and this permission notice shall be included in all copies or
//! > substantial portions of the Software.
//! >
//! > THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING
//! > BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
//! > NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
//! > DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
//! > OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

/// Every icon of the set. The name says what is drawn, not what an app uses it for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    ArrowDown,
    ArrowUp,
    Back,
    Book,
    Bottle,
    Calendar,
    Canister,
    Cart,
    Check,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    Clear,
    Clock,
    Close,
    CloudOff,
    Database,
    Edit,
    External,
    Heart,
    Image,
    Info,
    Leaf,
    MapPin,
    Menu,
    MessageCircle,
    MessageSquare,
    Minus,
    Pause,
    People,
    Person,
    Pin,
    Play,
    Plus,
    Pot,
    Refresh,
    Search,
    Send,
    Shaker,
    Sliders,
    Star,
    Stop,
    Swap,
    Trash,
    Warning,
}

impl Icon {
    /// Every icon, in the order of the enum.
    pub const ALL: [Icon; 45] = [
        Icon::ArrowDown,
        Icon::ArrowUp,
        Icon::Back,
        Icon::Book,
        Icon::Bottle,
        Icon::Calendar,
        Icon::Canister,
        Icon::Cart,
        Icon::Check,
        Icon::ChevronDown,
        Icon::ChevronLeft,
        Icon::ChevronRight,
        Icon::Clear,
        Icon::Clock,
        Icon::Close,
        Icon::CloudOff,
        Icon::Database,
        Icon::Edit,
        Icon::External,
        Icon::Heart,
        Icon::Image,
        Icon::Info,
        Icon::Leaf,
        Icon::MapPin,
        Icon::Menu,
        Icon::MessageCircle,
        Icon::MessageSquare,
        Icon::Minus,
        Icon::Pause,
        Icon::People,
        Icon::Person,
        Icon::Pin,
        Icon::Play,
        Icon::Plus,
        Icon::Pot,
        Icon::Refresh,
        Icon::Search,
        Icon::Send,
        Icon::Shaker,
        Icon::Sliders,
        Icon::Star,
        Icon::Stop,
        Icon::Swap,
        Icon::Trash,
        Icon::Warning,
    ];

    /// The path data: one or more `d` values of `<path>` elements.
    pub fn paths(self) -> &'static [&'static str] {
        match self {
            Icon::ArrowDown => &["M12 5v14M19 12l-7 7-7-7"],
            Icon::ArrowUp => &["M12 19V5M5 12l7-7 7 7"],
            // A long chevron: the way back to the page before.
            Icon::Back => &["M15 5l-7 7 7 7"],
            Icon::Book => &[
                "M4 19.5A2.5 2.5 0 0 1 6.5 17H20V3H6.5A2.5 2.5 0 0 0 4 5.5v14zM4 19.5A2.5 2.5 0 0 0 6.5 22H20v-5M9 8h7M9 12h5",
            ],
            // A bottle with a drop inside.
            Icon::Bottle => &[
                "M8 3h8M9 3v3L7 9v11a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1V9l-2-3V3M12 11c-1.6 2.1-2.4 3.4-2.4 4.4a2.4 2.4 0 0 0 4.8 0c0-1-.8-2.3-2.4-4.4z",
            ],
            Icon::Calendar => &[
                "M5 5h14a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zM3 10h18M8 3v4M16 3v4",
            ],
            // A lidded jar with two label lines.
            Icon::Canister => {
                &["M8 3h8M7 6h10M6 6v13a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V6M9 11h6M9 15h6"]
            }
            Icon::Cart => &[
                "M3 4h2l2.4 11.2a2 2 0 0 0 2 1.6h7.6a2 2 0 0 0 2-1.5L21 8H6M8.5 20.5a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0-3 0zM15.5 20.5a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0-3 0z",
            ],
            Icon::Check => &["M20 6L9 17l-5-5"],
            Icon::ChevronDown => &["M6 9l6 6 6-6"],
            Icon::ChevronLeft => &["M14 6l-6 6 6 6"],
            Icon::ChevronRight => &["M10 6l6 6-6 6"],
            // A small x: empties a field (a search field's clear button).
            Icon::Clear => &["M7.5 7.5l9 9", "M16.5 7.5l-9 9"],
            Icon::Clock => &["M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18zM12 7v5l3 2"],
            // The full-size x: closes a sheet, a toast, a panel.
            Icon::Close => &["M18 6L6 18M6 6l12 12"],
            Icon::CloudOff => &[
                "M22.6 16.9A5 5 0 0 0 18 10h-1.3a8 8 0 0 0-7-6M5 5a8 8 0 0 0 4 15h9a5 5 0 0 0 1.7-.3M1 1l22 22",
            ],
            Icon::Database => &[
                "M12 4c4.4 0 8 1.3 8 3s-3.6 3-8 3-8-1.3-8-3 3.6-3 8-3z",
                "M4 7v5c0 1.7 3.6 3 8 3s8-1.3 8-3V7",
                "M4 12v5c0 1.7 3.6 3 8 3s8-1.3 8-3v-5",
            ],
            // A pencil.
            Icon::Edit => &["M4 20h4L19 9l-4-4L4 16z", "M13.5 6.5l4 4"],
            Icon::External => {
                &["M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6M15 3h6v6M10 14L21 3"]
            }
            Icon::Heart => &[
                "M20.8 4.6a5.5 5.5 0 0 0-7.7 0L12 5.7l-1.1-1.1a5.5 5.5 0 0 0-7.7 7.8l1 1L12 21.2l7.8-7.8 1-1a5.5 5.5 0 0 0 0-7.8z",
            ],
            Icon::Image => &[
                "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zM8.5 7a1.5 1.5 0 1 0 0 3a1.5 1.5 0 1 0 0-3zM21 15l-5-5L5 21",
            ],
            // An i in a circle (Feather's "info", on the set's 9 px circle): what a notice of the
            // kind Info draws (0.5.0).
            Icon::Info => &[
                "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18z",
                "M12 16v-5",
                "M12 8h.01",
            ],
            Icon::Leaf => &[
                "M11 20A7 7 0 0 1 9.8 6.1C15.5 5 17 4.5 19 2c1 2 2 4.2 2 8 0 5.5-4.8 10-10 10zM2 21c0-3 1.9-5.4 5.1-6",
            ],
            Icon::MapPin => &[
                "M12 21s-7-6.2-7-11.5a7 7 0 0 1 14 0C19 14.8 12 21 12 21z",
                "M12 12a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z",
            ],
            // Three lines.
            Icon::Menu => &["M4 7h16", "M4 12h16", "M4 17h16"],
            // A round speech bubble.
            Icon::MessageCircle => &["M21 12a8 8 0 0 1-11.6 7.1L4 20l1-4.6A8 8 0 1 1 21 12z"],
            // A square speech bubble with two lines of text.
            Icon::MessageSquare => &["M4 5h16v11H9l-5 4z", "M8 9.5h8", "M8 12.5h5"],
            Icon::Minus => &["M5 12h14"],
            Icon::Pause => &["M8 5.5v13", "M16 5.5v13"],
            Icon::People => &[
                "M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7z",
                "M2 20a7 7 0 0 1 14 0",
                "M16 4.5a3.5 3.5 0 0 1 0 6.5",
                "M18.5 14a6.5 6.5 0 0 1 3.5 6",
            ],
            Icon::Person => &["M12 4a4 4 0 1 0 0 8a4 4 0 1 0 0-8zM4 21c1.5-4 4.5-6 8-6s6.5 2 8 6"],
            // A pushpin.
            Icon::Pin => &["M9 3h6M10 3v6l-3 4h10l-3-4V3M12 13v8"],
            Icon::Play => &["M8 5.5v13l10.5-6.5z"],
            Icon::Plus => &["M12 5v14M5 12h14"],
            // A pot with steam.
            Icon::Pot => &["M4 11h16a8 8 0 0 1-16 0zM2 11h20M9 7c0-2 2-2 2-4M14 7c0-2 2-2 2-4"],
            Icon::Refresh => &["M23 4v6h-6M20.5 15a9 9 0 1 1-2.1-9.4L23 10"],
            Icon::Search => &["M11 4a7 7 0 1 0 0 14a7 7 0 1 0 0-14zM21 21l-4.3-4.3"],
            Icon::Send => &["M4 12l16-8-6 16-2.5-6.5z", "M11.5 13.5L20 4"],
            // A shaker: lid, shoulders, a body with a label line.
            Icon::Shaker => &["M9 3h6v3l2 3v11a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1V9l2-3zM7 13h10"],
            // Three sliders: options, settings of one thing.
            Icon::Sliders => &[
                "M4 6h9", "M17 6h3", "M15 4v4", "M4 12h3", "M11 12h9", "M9 10v4", "M4 18h11",
                "M19 18h1", "M17 16v4",
            ],
            Icon::Star => {
                &["M12 2l3.1 6.3 6.9 1-5 4.9 1.2 6.8-6.2-3.2-6.2 3.2L7 14.2 2 9.3l6.9-1z"]
            }
            Icon::Stop => &["M7 7h10v10H7z"],
            Icon::Swap => &["M7 7h13l-4-4M17 17H4l4 4"],
            Icon::Trash => &["M3 6h18M8 6V4h8v2M19 6l-1 14H6L5 6M10 11v6M14 11v6"],
            Icon::Warning => &[
                "M10.3 3.9L1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0zM12 9v4M12 17h.01",
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// Its place in [`Icon::ALL`]. A match, so a new variant does not compile until it is
    /// listed here, which makes the completeness test below see it.
    fn place(icon: Icon) -> usize {
        match icon {
            Icon::ArrowDown => 0,
            Icon::ArrowUp => 1,
            Icon::Back => 2,
            Icon::Book => 3,
            Icon::Bottle => 4,
            Icon::Calendar => 5,
            Icon::Canister => 6,
            Icon::Cart => 7,
            Icon::Check => 8,
            Icon::ChevronDown => 9,
            Icon::ChevronLeft => 10,
            Icon::ChevronRight => 11,
            Icon::Clear => 12,
            Icon::Clock => 13,
            Icon::Close => 14,
            Icon::CloudOff => 15,
            Icon::Database => 16,
            Icon::Edit => 17,
            Icon::External => 18,
            Icon::Heart => 19,
            Icon::Image => 20,
            Icon::Info => 21,
            Icon::Leaf => 22,
            Icon::MapPin => 23,
            Icon::Menu => 24,
            Icon::MessageCircle => 25,
            Icon::MessageSquare => 26,
            Icon::Minus => 27,
            Icon::Pause => 28,
            Icon::People => 29,
            Icon::Person => 30,
            Icon::Pin => 31,
            Icon::Play => 32,
            Icon::Plus => 33,
            Icon::Pot => 34,
            Icon::Refresh => 35,
            Icon::Search => 36,
            Icon::Send => 37,
            Icon::Shaker => 38,
            Icon::Sliders => 39,
            Icon::Star => 40,
            Icon::Stop => 41,
            Icon::Swap => 42,
            Icon::Trash => 43,
            Icon::Warning => 44,
        }
    }

    #[test]
    fn every_icon_is_listed_once_in_all() {
        for (index, icon) in Icon::ALL.iter().enumerate() {
            assert_eq!(place(*icon), index, "{icon:?} out of place in ALL");
        }
        let distinct: BTreeSet<usize> = Icon::ALL.iter().map(|i| place(*i)).collect();
        assert_eq!(distinct.len(), Icon::ALL.len());
    }

    #[test]
    fn every_icon_is_drawn_with_path_data_only() {
        let mut drawings = BTreeSet::new();
        for icon in Icon::ALL {
            let paths = icon.paths();
            assert!(!paths.is_empty(), "{icon:?} draws nothing");
            for d in paths {
                assert!(d.starts_with('M'), "{icon:?}: {d}");
                assert!(
                    d.chars()
                        .all(|c| c.is_ascii_digit() || " .-MmLlHhVvCcSsQqTtAaZz".contains(c)),
                    "{icon:?}: {d}"
                );
            }
            // No two icons look the same.
            assert!(
                drawings.insert(paths.join(" ")),
                "{icon:?} repeats a drawing"
            );
        }
    }

    #[test]
    fn feathers_notice_keeps_its_copyright_line() {
        // The MIT licence: the copyright notice and the permission notice go with every copy of
        // Feather's drawings.
        let source = include_str!("icon.rs");
        for line in [
            "//! > The MIT License (MIT)",
            "//! > Copyright (c) 2013-2023 ",
            "//! > The above copyright notice and this permission notice shall be included in all",
        ] {
            assert!(source.contains(line), "the module doc lost {line:?}");
        }
    }
}

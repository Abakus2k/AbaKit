//! One icon set: stroked line icons on a 24 px grid, drawn in `currentColor`. This module holds
//! the drawings (the `d` values of each icon's paths); aba-ui renders them as inline SVG
//! (`aba_ui::icon`) and aba-kit's maud twins render the same markup, so both sides draw the same
//! icon. aba-theme.css sizes them with `.icon` (20 px; 24 px in a navigation tab, 14 px in a
//! badge).
//!
//! Moved here from aba-ui's `icon.rs` unchanged in 0.4.0.
//!
//! Heart, star, check, close, warning, external, refresh, image and info follow Feather Icons
//! (<https://feathericons.com>), and so do the 0.5.0 icons camera, microphone, speaker
//! (Feather's volume-2), branch (git-branch), pen (edit-3), chevrons right, dots horizontal and
//! dots vertical (more-horizontal, more-vertical); the outline of sound file is Feather's file and
//! the turn of refresh with a check is Feather's rotate-cw, made smaller. Of the 0.6.0 icons, trophy (Feather's
//! award), volume off (volume-x), skip forward, timer (watch), lock, download and gear (settings)
//! follow Feather too; flame, scale and gem are drawn in the same style. The others were drawn
//! for the apps this set came from, in the same style (24 px grid, a 2 px stroke with round caps
//! and joins, no fill). The names say what is drawn; [`Icon::Back`] is the long chevron of a
//! "back" link (kept under its 0.3 name), [`Icon::ChevronLeft`] the short one of a pager.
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
    /// An arrow down onto two lines (0.5.0): what comes below goes, as "delete everything below".
    ArrowDownToLines,
    /// An arrow to the right that stops at a bar (0.5.0): go on, continue.
    ArrowRightToBar,
    ArrowUp,
    Back,
    Book,
    Bottle,
    /// A line that forks off another, each with a dot (0.5.0): a branch.
    Branch,
    /// A broom (0.5.0): sweep, clear everything away.
    Broom,
    /// A light bulb (0.5.0): an idea, something remembered.
    Bulb,
    Calendar,
    /// A camera (0.5.0).
    Camera,
    Canister,
    Cart,
    Check,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    /// Two chevrons to the right (0.5.0): more, further.
    ChevronsRight,
    Clear,
    Clock,
    Close,
    CloudOff,
    Database,
    /// Three dots in a row (0.5.0): a menu of more actions.
    DotsHorizontal,
    /// Three dots in a column (0.5.0): a menu of more actions.
    DotsVertical,
    /// An arrow down onto a tray (0.6.0): download, save a file.
    Download,
    Edit,
    External,
    /// A flame (0.6.0): a streak.
    Flame,
    /// A gear (0.6.0): settings (Feather's settings).
    Gear,
    /// A cut gem (0.6.0): a diamond.
    Gem,
    Heart,
    Image,
    Info,
    Leaf,
    /// A closed padlock (0.6.0): locked.
    Lock,
    MapPin,
    Menu,
    MessageCircle,
    MessageSquare,
    /// A microphone (0.5.0).
    Microphone,
    Minus,
    Pause,
    /// A pen writing on a line (0.5.0); [`Icon::Edit`] is the pencil.
    Pen,
    People,
    Person,
    Pin,
    Play,
    Plus,
    Pot,
    Refresh,
    /// The refresh arrow turning around a check mark (0.5.0): done again, rewritten.
    RefreshCheck,
    /// A balance scale (0.6.0): weight, weighing.
    Scale,
    Search,
    Send,
    Shaker,
    /// A triangle pointing right at a bar (0.6.0): skip ahead (Feather's skip-forward).
    SkipForward,
    Sliders,
    /// A page with a folded corner and sound bars on it (0.5.0): a sound file.
    SoundFile,
    /// A four-pointed spark with a small one beside it (0.5.0): made for you, generated.
    Spark,
    /// A loudspeaker with two sound waves (0.5.0): read aloud.
    Speaker,
    Star,
    Stop,
    Swap,
    /// A stopwatch-like watch face with its strap (0.6.0): a timer (Feather's watch).
    Timer,
    Trash,
    /// A medal on two ribbons (0.6.0): a record, an award (Feather's award).
    Trophy,
    /// A loudspeaker crossed out (0.6.0): sound off (Feather's volume-x).
    VolumeOff,
    Warning,
}

impl Icon {
    /// Every icon, in the order of the enum.
    pub const ALL: [Icon; 70] = [
        Icon::ArrowDown,
        Icon::ArrowDownToLines,
        Icon::ArrowRightToBar,
        Icon::ArrowUp,
        Icon::Back,
        Icon::Book,
        Icon::Bottle,
        Icon::Branch,
        Icon::Broom,
        Icon::Bulb,
        Icon::Calendar,
        Icon::Camera,
        Icon::Canister,
        Icon::Cart,
        Icon::Check,
        Icon::ChevronDown,
        Icon::ChevronLeft,
        Icon::ChevronRight,
        Icon::ChevronsRight,
        Icon::Clear,
        Icon::Clock,
        Icon::Close,
        Icon::CloudOff,
        Icon::Database,
        Icon::DotsHorizontal,
        Icon::DotsVertical,
        Icon::Download,
        Icon::Edit,
        Icon::External,
        Icon::Flame,
        Icon::Gear,
        Icon::Gem,
        Icon::Heart,
        Icon::Image,
        Icon::Info,
        Icon::Leaf,
        Icon::Lock,
        Icon::MapPin,
        Icon::Menu,
        Icon::MessageCircle,
        Icon::MessageSquare,
        Icon::Microphone,
        Icon::Minus,
        Icon::Pause,
        Icon::Pen,
        Icon::People,
        Icon::Person,
        Icon::Pin,
        Icon::Play,
        Icon::Plus,
        Icon::Pot,
        Icon::Refresh,
        Icon::RefreshCheck,
        Icon::Scale,
        Icon::Search,
        Icon::Send,
        Icon::Shaker,
        Icon::SkipForward,
        Icon::Sliders,
        Icon::SoundFile,
        Icon::Spark,
        Icon::Speaker,
        Icon::Star,
        Icon::Stop,
        Icon::Swap,
        Icon::Timer,
        Icon::Trash,
        Icon::Trophy,
        Icon::VolumeOff,
        Icon::Warning,
    ];

    /// The path data: one or more `d` values of `<path>` elements.
    pub fn paths(self) -> &'static [&'static str] {
        match self {
            Icon::ArrowDown => &["M12 5v14M19 12l-7 7-7-7"],
            // The arrow stops above the first of the two lines.
            Icon::ArrowDownToLines => &["M12 3v10", "M8 9l4 4 4-4", "M5 17h14", "M5 21h14"],
            // The arrow's tip stops short of the bar.
            Icon::ArrowRightToBar => &["M3 12h13", "M11 7l5 5-5 5", "M20 5v14"],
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
            // Feather's git-branch: a stem, two dots and the curve from one to the other.
            Icon::Branch => &[
                "M6 3v12",
                "M18 3a3 3 0 1 0 0 6a3 3 0 1 0 0-6z",
                "M6 15a3 3 0 1 0 0 6a3 3 0 1 0 0-6z",
                "M18 9a9 9 0 0 1-9 9",
            ],
            // A slanted handle, the head of bristles widening to the floor, two bristle lines.
            Icon::Broom => &[
                "M12 12l4.5-9",
                "M8 12h8l3 9H5z",
                "M10 21l.8-4.5",
                "M14 21l-.8-4.5",
            ],
            // The glass on its neck, and the two rings of the base.
            Icon::Bulb => &[
                "M9 16.5c0-1.6-.6-2.4-1.5-3.3A6 6 0 1 1 16.5 13.2c-.9.9-1.5 1.7-1.5 3.3z",
                "M9 19.5h6",
                "M10 22h4",
            ],
            Icon::Calendar => &[
                "M5 5h14a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zM3 10h18M8 3v4M16 3v4",
            ],
            Icon::Camera => &[
                "M23 19a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4l2-3h6l2 3h4a2 2 0 0 1 2 2z",
                "M12 9a4 4 0 1 0 0 8a4 4 0 1 0 0-8z",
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
            Icon::ChevronsRight => &["M13 17l5-5-5-5", "M6 17l5-5-5-5"],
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
            // Three dots of 1 px radius (a 4 px dot with the stroke).
            Icon::DotsHorizontal => &[
                "M12 11a1 1 0 1 0 0 2a1 1 0 1 0 0-2z",
                "M19 11a1 1 0 1 0 0 2a1 1 0 1 0 0-2z",
                "M5 11a1 1 0 1 0 0 2a1 1 0 1 0 0-2z",
            ],
            Icon::DotsVertical => &[
                "M12 11a1 1 0 1 0 0 2a1 1 0 1 0 0-2z",
                "M12 4a1 1 0 1 0 0 2a1 1 0 1 0 0-2z",
                "M12 18a1 1 0 1 0 0 2a1 1 0 1 0 0-2z",
            ],
            // Feather's download: a tray, and an arrow down onto it.
            Icon::Download => &[
                "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4",
                "M7 10l5 5 5-5",
                "M12 15V3",
            ],
            // A pencil.
            Icon::Edit => &["M4 20h4L19 9l-4-4L4 16z", "M13.5 6.5l4 4"],
            Icon::External => {
                &["M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6M15 3h6v6M10 14L21 3"]
            }
            // A flame: a rounded body and a notch on its left, drawn for the set.
            Icon::Flame => &[
                "M12 2c.5 4 5 6.5 5 12a5 5 0 0 1-10 0c0-2.2.9-3.8 2-5c.2 1.6.9 2.5 2 3c-.5-3.5-.5-6.5 1-10z",
            ],
            // Feather's settings: a gear with eight teeth around a round hub.
            Icon::Gear => &[
                "M12 9a3 3 0 1 0 0 6a3 3 0 1 0 0-6z",
                "M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z",
            ],
            // A cut gem: the crown, the pavilion and the girdle between them.
            Icon::Gem => &[
                "M6 3h12l4 6-10 12L2 9z",
                "M11 3L8 9l4 12 4-12-3-6",
                "M2 9h20",
            ],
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
            // Feather's lock: the body and the shackle.
            Icon::Lock => &[
                "M5 11h14a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2z",
                "M7 11V7a5 5 0 0 1 10 0v4",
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
            // Feather's mic: the capsule, its holder and the stand.
            Icon::Microphone => &[
                "M12 1a3 3 0 0 0-3 3v8a3 3 0 0 0 6 0V4a3 3 0 0 0-3-3z",
                "M19 10v2a7 7 0 0 1-14 0v-2",
                "M12 19v4",
                "M8 23h8",
            ],
            Icon::Minus => &["M5 12h14"],
            Icon::Pause => &["M8 5.5v13", "M16 5.5v13"],
            // Feather's edit-3: a pen and the line it writes.
            Icon::Pen => &[
                "M12 20h9",
                "M16.5 3.5a2.121 2.121 0 0 1 3 3L7 19l-4 1 1-4L16.5 3.5z",
            ],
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
            // The turn of Refresh, made smaller (0.85 around the centre), around a check mark.
            Icon::RefreshCheck => &[
                "M21.4 5.2v5.1h-5.1",
                "M19.2 14.6a7.7 7.7 0 1 1-1.8-8L21.4 10.3",
                "M8.8 12.2l2.2 2.2 4.2-4.2",
            ],
            // A balance scale: the post and its foot, the beam, and a pan on each side.
            Icon::Scale => &[
                "M12 3v18",
                "M8 21h8",
                "M5 6h14",
                "M5 6l-3 7a3 3 0 0 0 6 0z",
                "M19 6l-3 7a3 3 0 0 0 6 0z",
            ],
            Icon::Search => &["M11 4a7 7 0 1 0 0 14a7 7 0 1 0 0-14zM21 21l-4.3-4.3"],
            Icon::Send => &["M4 12l16-8-6 16-2.5-6.5z", "M11.5 13.5L20 4"],
            // A shaker: lid, shoulders, a body with a label line.
            Icon::Shaker => &["M9 3h6v3l2 3v11a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1V9l2-3zM7 13h10"],
            // Feather's skip-forward: a triangle and the bar it runs into.
            Icon::SkipForward => &["M5 4l10 8-10 8z", "M19 5v14"],
            // Three sliders: options, settings of one thing.
            Icon::Sliders => &[
                "M4 6h9", "M17 6h3", "M15 4v4", "M4 12h3", "M11 12h9", "M9 10v4", "M4 18h11",
                "M19 18h1", "M17 16v4",
            ],
            // Feather's file (a page with a folded corner) with four sound bars on it.
            Icon::SoundFile => &[
                "M13 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9z",
                "M13 2v7h7",
                "M8 15v2",
                "M10.7 13v6",
                "M13.3 14v4",
                "M16 15v2",
            ],
            // A four-pointed spark with curved sides, and a small twinkle at its upper right.
            Icon::Spark => &[
                "M10 5Q10.8 12.2 18 13Q10.8 13.8 10 21Q9.2 13.8 2 13Q9.2 12.2 10 5z",
                "M19 2.5v5",
                "M16.5 5h5",
            ],
            // Feather's volume-2: the speaker and two waves.
            Icon::Speaker => &[
                "M11 5L6 9H2v6h4l5 4V5z",
                "M19.07 4.93a10 10 0 0 1 0 14.14M15.54 8.46a5 5 0 0 1 0 7.07",
            ],
            Icon::Star => {
                &["M12 2l3.1 6.3 6.9 1-5 4.9 1.2 6.8-6.2-3.2-6.2 3.2L7 14.2 2 9.3l6.9-1z"]
            }
            Icon::Stop => &["M7 7h10v10H7z"],
            Icon::Swap => &["M7 7h13l-4-4M17 17H4l4 4"],
            // Feather's watch: the face and the two halves of the strap.
            Icon::Timer => &[
                "M12 5a7 7 0 1 0 0 14a7 7 0 1 0 0-14z",
                "M12 9v3l1.5 1.5",
                "M16.51 17.35l-.35 3.83a2 2 0 0 1-2 1.82H9.83a2 2 0 0 1-2-1.82l-.35-3.83",
                "M7.49 6.65l.35-3.83A2 2 0 0 1 9.83 1h4.35a2 2 0 0 1 2 1.82l.35 3.83",
            ],
            Icon::Trash => &["M3 6h18M8 6V4h8v2M19 6l-1 14H6L5 6M10 11v6M14 11v6"],
            // Feather's award: a medal and its two ribbons.
            Icon::Trophy => &[
                "M12 1a7 7 0 1 0 0 14a7 7 0 1 0 0-14z",
                "M8.21 13.89L7 23l5-3 5 3-1.21-9.12",
            ],
            // Feather's volume-x: the speaker and a cross.
            Icon::VolumeOff => &["M11 5L6 9H2v6h4l5 4V5z", "M23 9l-6 6", "M17 9l6 6"],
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
            Icon::ArrowDownToLines => 1,
            Icon::ArrowRightToBar => 2,
            Icon::ArrowUp => 3,
            Icon::Back => 4,
            Icon::Book => 5,
            Icon::Bottle => 6,
            Icon::Branch => 7,
            Icon::Broom => 8,
            Icon::Bulb => 9,
            Icon::Calendar => 10,
            Icon::Camera => 11,
            Icon::Canister => 12,
            Icon::Cart => 13,
            Icon::Check => 14,
            Icon::ChevronDown => 15,
            Icon::ChevronLeft => 16,
            Icon::ChevronRight => 17,
            Icon::ChevronsRight => 18,
            Icon::Clear => 19,
            Icon::Clock => 20,
            Icon::Close => 21,
            Icon::CloudOff => 22,
            Icon::Database => 23,
            Icon::DotsHorizontal => 24,
            Icon::DotsVertical => 25,
            Icon::Download => 26,
            Icon::Edit => 27,
            Icon::External => 28,
            Icon::Flame => 29,
            Icon::Gear => 30,
            Icon::Gem => 31,
            Icon::Heart => 32,
            Icon::Image => 33,
            Icon::Info => 34,
            Icon::Leaf => 35,
            Icon::Lock => 36,
            Icon::MapPin => 37,
            Icon::Menu => 38,
            Icon::MessageCircle => 39,
            Icon::MessageSquare => 40,
            Icon::Microphone => 41,
            Icon::Minus => 42,
            Icon::Pause => 43,
            Icon::Pen => 44,
            Icon::People => 45,
            Icon::Person => 46,
            Icon::Pin => 47,
            Icon::Play => 48,
            Icon::Plus => 49,
            Icon::Pot => 50,
            Icon::Refresh => 51,
            Icon::RefreshCheck => 52,
            Icon::Scale => 53,
            Icon::Search => 54,
            Icon::Send => 55,
            Icon::Shaker => 56,
            Icon::SkipForward => 57,
            Icon::Sliders => 58,
            Icon::SoundFile => 59,
            Icon::Spark => 60,
            Icon::Speaker => 61,
            Icon::Star => 62,
            Icon::Stop => 63,
            Icon::Swap => 64,
            Icon::Timer => 65,
            Icon::Trash => 66,
            Icon::Trophy => 67,
            Icon::VolumeOff => 68,
            Icon::Warning => 69,
        }
    }

    /// The icons of 0.5.0: named by what is drawn.
    const NEW_IN_0_5: [Icon; 15] = [
        Icon::Camera,
        Icon::Spark,
        Icon::Microphone,
        Icon::SoundFile,
        Icon::ArrowRightToBar,
        Icon::Branch,
        Icon::Speaker,
        Icon::Pen,
        Icon::ChevronsRight,
        Icon::DotsHorizontal,
        Icon::DotsVertical,
        Icon::Bulb,
        Icon::ArrowDownToLines,
        Icon::Broom,
        Icon::RefreshCheck,
    ];

    /// The icons of 0.6.0: named by what is drawn.
    const NEW_IN_0_6: [Icon; 10] = [
        Icon::Trophy,
        Icon::Flame,
        Icon::VolumeOff,
        Icon::SkipForward,
        Icon::Timer,
        Icon::Lock,
        Icon::Download,
        Icon::Scale,
        Icon::Gear,
        Icon::Gem,
    ];

    /// The end points a path's commands reach (absolute and relative moves, lines and curves;
    /// arcs and curves by their end point), to check that a drawing stays on the 24 px grid.
    fn end_points(d: &str) -> Vec<(f64, f64)> {
        // Split into commands and numbers ("-" and a second "." start a new number).
        let mut tokens: Vec<String> = Vec::new();
        let mut number = String::new();
        for c in d.chars() {
            let starts_new = c == '-' || (c == '.' && number.contains('.'));
            if c.is_ascii_alphabetic() || c == ' ' || starts_new {
                if !number.is_empty() {
                    tokens.push(std::mem::take(&mut number));
                }
                if c.is_ascii_alphabetic() {
                    tokens.push(c.to_string());
                } else if c != ' ' {
                    number.push(c);
                }
            } else {
                number.push(c);
            }
        }
        if !number.is_empty() {
            tokens.push(number);
        }
        let (mut x, mut y, mut start) = (0.0_f64, 0.0_f64, (0.0_f64, 0.0_f64));
        let mut points = Vec::new();
        let mut at = 0;
        let mut command = 'M';
        while at < tokens.len() {
            if let Some(c) = tokens[at].chars().next().filter(char::is_ascii_alphabetic) {
                command = c;
                at += 1;
                if c == 'z' || c == 'Z' {
                    (x, y) = start;
                    points.push((x, y));
                    continue;
                }
            }
            let arity = match command.to_ascii_uppercase() {
                'H' | 'V' => 1,
                'M' | 'L' | 'T' => 2,
                'S' | 'Q' => 4,
                'C' => 6,
                'A' => 7,
                other => panic!("unknown command {other} in {d}"),
            };
            let n: Vec<f64> = tokens[at..at + arity]
                .iter()
                .map(|t| t.parse().unwrap_or_else(|_| panic!("{t} in {d}")))
                .collect();
            at += arity;
            let relative = command.is_ascii_lowercase();
            let (dx, dy) = if relative { (x, y) } else { (0.0, 0.0) };
            match command.to_ascii_uppercase() {
                'H' => x = n[0] + dx,
                'V' => y = n[0] + dy,
                _ => {
                    x = n[arity - 2] + dx;
                    y = n[arity - 1] + dy;
                }
            }
            if command.eq_ignore_ascii_case(&'M') {
                start = (x, y);
                // Further pairs after a move are lines.
                command = if relative { 'l' } else { 'L' };
            }
            points.push((x, y));
        }
        points
    }

    #[test]
    fn the_icons_of_0_5_are_in_the_set_and_on_the_grid() {
        for icon in NEW_IN_0_5 {
            assert!(Icon::ALL.contains(&icon), "{icon:?} not in ALL");
            for d in icon.paths() {
                for (x, y) in end_points(d) {
                    assert!(
                        (0.0..=24.0).contains(&x) && (0.0..=24.0).contains(&y),
                        "{icon:?} leaves the 24 px grid at ({x}, {y}): {d}"
                    );
                }
            }
        }
        let distinct: std::collections::HashSet<Icon> = NEW_IN_0_5.into_iter().collect();
        assert_eq!(distinct.len(), NEW_IN_0_5.len(), "an icon listed twice");
    }

    #[test]
    fn the_icons_of_0_6_are_in_the_set_and_on_the_grid() {
        for icon in NEW_IN_0_6 {
            assert!(Icon::ALL.contains(&icon), "{icon:?} not in ALL");
            assert!(!NEW_IN_0_5.contains(&icon), "{icon:?} is older");
            for d in icon.paths() {
                for (x, y) in end_points(d) {
                    assert!(
                        (0.0..=24.0).contains(&x) && (0.0..=24.0).contains(&y),
                        "{icon:?} leaves the 24 px grid at ({x}, {y}): {d}"
                    );
                }
            }
        }
        let distinct: std::collections::HashSet<Icon> = NEW_IN_0_6.into_iter().collect();
        assert_eq!(distinct.len(), NEW_IN_0_6.len(), "an icon listed twice");
    }

    #[test]
    fn the_grid_check_reads_paths() {
        assert_eq!(end_points("M12 5v14"), vec![(12.0, 5.0), (12.0, 19.0)]);
        assert_eq!(
            end_points("M8 9l4 4 4-4"),
            vec![(8.0, 9.0), (12.0, 13.0), (16.0, 9.0)]
        );
        assert_eq!(end_points("M10 1l.5.5")[1], (10.5, 1.5));
        let arc = end_points("M12 3a9 9 0 1 0 0 18");
        assert_eq!(arc[1], (12.0, 21.0));
        assert!(
            end_points("M30 1h1")
                .iter()
                .any(|(x, _)| !(0.0..=24.0).contains(x))
        );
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
        // The icons taken from Feather are named in the module doc's list.
        let doc: Vec<&str> = source
            .lines()
            .filter_map(|line| line.strip_prefix("//!"))
            .map(str::trim)
            .collect();
        let doc = doc.join(" ");
        for name in [
            "the 0.5.0 icons camera, microphone, speaker (Feather's volume-2), branch (git-branch), \
             pen (edit-3), chevrons right, dots horizontal and dots vertical",
            "the outline of sound file is Feather's file",
            "the turn of refresh with a check is Feather's rotate-cw",
        ] {
            assert!(doc.contains(name), "the Feather list lost {name:?}");
        }
    }
}

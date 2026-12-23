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
//! follow Feather too, and so do the octagon with an exclamation mark of 0.10.0 (Feather's
//! alert-octagon) and the sun and the moon of 0.11.0 (Feather's sun and moon); flame, scale, gem
//! and the bright sun of 0.11.0 are drawn in the same style; the gauge of 0.12.0 follows Lucide's
//! gauge, under Lucide's licence below. The others were drawn
//! for the apps this set came from, in the same style (24 px grid, a 2 px stroke with round caps
//! and joins, no fill). The names say what is drawn; [`Icon::Back`] is the long chevron of a
//! "back" link (kept under its 0.3 name), [`Icon::ChevronLeft`] the short one of a pager.
//!
//! The 23 icons of 0.8.0 (food and kitchen: utensils, soup, carrot, sandwich, coffee, ice cream,
//! cake, wheat, cup, droplet, shield check, snowflake, fridge, package, basket, apple, fish,
//! drumstick, milk, egg, nut, bean, mushroom) follow Lucide (<https://lucide.dev>): Feather has
//! none of them. Of Lucide's drawings apple, basket (shopping-basket), bean, cake, carrot, coffee,
//! cup (cup-soda), droplet, drumstick, egg, fish, fridge (refrigerator), ice cream
//! (ice-cream-cone), milk, nut, package, sandwich, shield check, snowflake, soup, utensils and wheat
//! are taken with their lines written as one set of paths (a relative first move became an
//! absolute one, a rect and a polyline became paths), the same drawing on the same 24 px grid with
//! a 2 px round stroke. Lucide has no mushroom: it is drawn for the set in the same style. None of
//! the Lucide icons used here is one of those Lucide took from Feather, so Lucide's own licence
//! applies, kept here as it asks:
//!
//! > ISC License
//! >
//! > Copyright (c) 2026 Lucide Icons and Contributors
//! >
//! > Permission to use, copy, modify, and/or distribute this software for any
//! > purpose with or without fee is hereby granted, provided that the above
//! > copyright notice and this permission notice appear in all copies.
//! >
//! > THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
//! > WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
//! > MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
//! > ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
//! > WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
//! > ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
//! > OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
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
    /// An apple with its stalk (0.8.0).
    Apple,
    ArrowDown,
    /// An arrow down onto two lines (0.5.0): what comes below goes, as "delete everything below".
    ArrowDownToLines,
    /// An arrow to the right that stops at a bar (0.5.0): go on, continue.
    ArrowRightToBar,
    ArrowUp,
    Back,
    /// A shopping basket with a handle of slats (0.8.0).
    Basket,
    /// A bean (0.8.0): pulses.
    Bean,
    Book,
    Bottle,
    /// A line that forks off another, each with a dot (0.5.0): a branch.
    Branch,
    /// A broom (0.5.0): sweep, clear everything away.
    Broom,
    /// A light bulb (0.5.0): an idea, something remembered.
    Bulb,
    /// A cake with three candles (0.8.0): dessert.
    Cake,
    Calendar,
    /// A camera (0.5.0).
    Camera,
    Canister,
    /// A carrot with its leaves (0.8.0): vegetables.
    Carrot,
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
    /// A cup with a handle and three wisps of steam (0.8.0): a hot drink.
    Coffee,
    /// Two sheets, one behind the other (0.10.0): copy (Feather's copy).
    Copy,
    /// A tall cup with a lid straw (0.8.0): a cold drink.
    Cup,
    Database,
    /// Three dots in a row (0.5.0): a menu of more actions.
    DotsHorizontal,
    /// Three dots in a column (0.5.0): a menu of more actions.
    DotsVertical,
    /// An arrow down onto a tray (0.6.0): download, save a file.
    Download,
    /// A drop (0.8.0): liquid, water.
    Droplet,
    /// A drumstick (0.8.0): poultry, meat on the bone.
    Drumstick,
    Edit,
    /// An egg (0.8.0).
    Egg,
    External,
    /// A fish (0.8.0).
    Fish,
    /// A flame (0.6.0): a streak.
    Flame,
    /// A refrigerator with a freezer door and a handle (0.8.0): cold storage.
    Fridge,
    /// A dial with a needle (0.12.0): a dashboard (Lucide's gauge).
    Gauge,
    /// A gear (0.6.0): settings (Feather's settings).
    Gear,
    /// A cut gem (0.6.0): a diamond.
    Gem,
    Heart,
    /// A scoop on a cone (0.8.0): ice cream.
    IceCream,
    Image,
    Info,
    Leaf,
    /// A closed padlock (0.6.0): locked.
    Lock,
    MapPin,
    /// Four corners outwards (0.10.0): full screen, show everything (Feather's maximize).
    Maximize,
    Menu,
    MessageCircle,
    MessageSquare,
    /// A microphone (0.5.0).
    Microphone,
    /// A milk carton with a wave on it (0.8.0): dairy.
    Milk,
    /// Four corners inwards (0.10.0): leave the full screen (Feather's minimize).
    Minimize,
    Minus,
    /// A crescent moon (0.11.0): night (Feather's moon).
    Moon,
    /// A mushroom (0.8.0).
    Mushroom,
    /// A nut in its shell (0.8.0).
    Nut,
    /// A parcel, a box (0.8.0): packaged goods.
    Package,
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
    /// A sandwich (0.8.0): bread, a snack.
    Sandwich,
    /// A balance scale (0.6.0): weight, weighing.
    Scale,
    Search,
    Send,
    Shaker,
    /// A shield with a check mark (0.8.0): kept safe, verified.
    ShieldCheck,
    /// A triangle pointing left at a bar (0.10.0): the one before (Feather's skip-back).
    SkipBack,
    /// A triangle pointing right at a bar (0.6.0): skip ahead (Feather's skip-forward).
    SkipForward,
    Sliders,
    /// A snowflake (0.8.0): frozen.
    Snowflake,
    /// A page with a folded corner and sound bars on it (0.5.0): a sound file.
    SoundFile,
    /// A bowl of soup with steam and a spoon (0.8.0).
    Soup,
    /// A four-pointed spark with a small one beside it (0.5.0): made for you, generated.
    Spark,
    /// A loudspeaker with two sound waves (0.5.0): read aloud.
    Speaker,
    Star,
    Stop,
    /// A sun with short rays (0.11.0): day (Feather's sun).
    Sun,
    /// A sun with a solid disc and long rays (0.11.0): bright sunlight.
    SunBright,
    Swap,
    /// A stopwatch-like watch face with its strap (0.6.0): a timer (Feather's watch).
    Timer,
    Trash,
    /// A medal on two ribbons (0.6.0): a record, an award (Feather's award).
    Trophy,
    /// A fork and a knife (0.8.0): a meal.
    Utensils,
    /// A loudspeaker crossed out (0.6.0): sound off (Feather's volume-x).
    VolumeOff,
    Warning,
    /// An octagon with an exclamation mark (0.10.0): the stronger sign beside [`Icon::Warning`]
    /// (Feather's alert-octagon).
    WarningOctagon,
    /// An ear of wheat (0.8.0): grain.
    Wheat,
}

impl Icon {
    /// Every icon, in the order of the enum.
    pub const ALL: [Icon; 102] = [
        Icon::Apple,
        Icon::ArrowDown,
        Icon::ArrowDownToLines,
        Icon::ArrowRightToBar,
        Icon::ArrowUp,
        Icon::Back,
        Icon::Basket,
        Icon::Bean,
        Icon::Book,
        Icon::Bottle,
        Icon::Branch,
        Icon::Broom,
        Icon::Bulb,
        Icon::Cake,
        Icon::Calendar,
        Icon::Camera,
        Icon::Canister,
        Icon::Carrot,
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
        Icon::Coffee,
        Icon::Copy,
        Icon::Cup,
        Icon::Database,
        Icon::DotsHorizontal,
        Icon::DotsVertical,
        Icon::Download,
        Icon::Droplet,
        Icon::Drumstick,
        Icon::Edit,
        Icon::Egg,
        Icon::External,
        Icon::Fish,
        Icon::Flame,
        Icon::Fridge,
        Icon::Gear,
        Icon::Gem,
        Icon::Heart,
        Icon::IceCream,
        Icon::Image,
        Icon::Info,
        Icon::Leaf,
        Icon::Lock,
        Icon::MapPin,
        Icon::Maximize,
        Icon::Menu,
        Icon::MessageCircle,
        Icon::MessageSquare,
        Icon::Microphone,
        Icon::Milk,
        Icon::Minimize,
        Icon::Minus,
        Icon::Mushroom,
        Icon::Nut,
        Icon::Package,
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
        Icon::Sandwich,
        Icon::Scale,
        Icon::Search,
        Icon::Send,
        Icon::Shaker,
        Icon::ShieldCheck,
        Icon::SkipBack,
        Icon::SkipForward,
        Icon::Sliders,
        Icon::Snowflake,
        Icon::SoundFile,
        Icon::Soup,
        Icon::Spark,
        Icon::Speaker,
        Icon::Star,
        Icon::Stop,
        Icon::Swap,
        Icon::Timer,
        Icon::Trash,
        Icon::Trophy,
        Icon::Utensils,
        Icon::VolumeOff,
        Icon::Warning,
        Icon::WarningOctagon,
        Icon::Wheat,
        Icon::Moon,
        Icon::Sun,
        Icon::SunBright,
        Icon::Gauge,
    ];

    /// The variant in kebab case, `dots-horizontal`: the icon's name where a text must say it (the
    /// usage log, 0.13.0).
    pub const fn name(self) -> &'static str {
        match self {
            Icon::Apple => "apple",
            Icon::ArrowDown => "arrow-down",
            Icon::ArrowDownToLines => "arrow-down-to-lines",
            Icon::ArrowRightToBar => "arrow-right-to-bar",
            Icon::ArrowUp => "arrow-up",
            Icon::Back => "back",
            Icon::Basket => "basket",
            Icon::Bean => "bean",
            Icon::Book => "book",
            Icon::Bottle => "bottle",
            Icon::Branch => "branch",
            Icon::Broom => "broom",
            Icon::Bulb => "bulb",
            Icon::Cake => "cake",
            Icon::Calendar => "calendar",
            Icon::Camera => "camera",
            Icon::Canister => "canister",
            Icon::Carrot => "carrot",
            Icon::Cart => "cart",
            Icon::Check => "check",
            Icon::ChevronDown => "chevron-down",
            Icon::ChevronLeft => "chevron-left",
            Icon::ChevronRight => "chevron-right",
            Icon::ChevronsRight => "chevrons-right",
            Icon::Clear => "clear",
            Icon::Clock => "clock",
            Icon::Close => "close",
            Icon::CloudOff => "cloud-off",
            Icon::Coffee => "coffee",
            Icon::Copy => "copy",
            Icon::Cup => "cup",
            Icon::Database => "database",
            Icon::DotsHorizontal => "dots-horizontal",
            Icon::DotsVertical => "dots-vertical",
            Icon::Download => "download",
            Icon::Droplet => "droplet",
            Icon::Drumstick => "drumstick",
            Icon::Edit => "edit",
            Icon::Egg => "egg",
            Icon::External => "external",
            Icon::Fish => "fish",
            Icon::Flame => "flame",
            Icon::Fridge => "fridge",
            Icon::Gear => "gear",
            Icon::Gem => "gem",
            Icon::Heart => "heart",
            Icon::IceCream => "ice-cream",
            Icon::Image => "image",
            Icon::Info => "info",
            Icon::Leaf => "leaf",
            Icon::Lock => "lock",
            Icon::MapPin => "map-pin",
            Icon::Maximize => "maximize",
            Icon::Menu => "menu",
            Icon::MessageCircle => "message-circle",
            Icon::MessageSquare => "message-square",
            Icon::Microphone => "microphone",
            Icon::Milk => "milk",
            Icon::Minimize => "minimize",
            Icon::Minus => "minus",
            Icon::Mushroom => "mushroom",
            Icon::Nut => "nut",
            Icon::Package => "package",
            Icon::Pause => "pause",
            Icon::Pen => "pen",
            Icon::People => "people",
            Icon::Person => "person",
            Icon::Pin => "pin",
            Icon::Play => "play",
            Icon::Plus => "plus",
            Icon::Pot => "pot",
            Icon::Refresh => "refresh",
            Icon::RefreshCheck => "refresh-check",
            Icon::Sandwich => "sandwich",
            Icon::Scale => "scale",
            Icon::Search => "search",
            Icon::Send => "send",
            Icon::Shaker => "shaker",
            Icon::ShieldCheck => "shield-check",
            Icon::SkipBack => "skip-back",
            Icon::SkipForward => "skip-forward",
            Icon::Sliders => "sliders",
            Icon::Snowflake => "snowflake",
            Icon::SoundFile => "sound-file",
            Icon::Soup => "soup",
            Icon::Spark => "spark",
            Icon::Speaker => "speaker",
            Icon::Star => "star",
            Icon::Stop => "stop",
            Icon::Swap => "swap",
            Icon::Timer => "timer",
            Icon::Trash => "trash",
            Icon::Trophy => "trophy",
            Icon::Utensils => "utensils",
            Icon::VolumeOff => "volume-off",
            Icon::Warning => "warning",
            Icon::WarningOctagon => "warning-octagon",
            Icon::Wheat => "wheat",
            Icon::Moon => "moon",
            Icon::Sun => "sun",
            Icon::SunBright => "sun-bright",
            Icon::Gauge => "gauge",
        }
    }

    /// The way back from [`name`](Self::name); `None` for any other text.
    pub fn parse_name(name: &str) -> Option<Icon> {
        Icon::ALL.into_iter().find(|icon| icon.name() == name)
    }

    /// The icon whose drawing is `paths`: all of them, in their order, since some icons share
    /// their first path. `None` for another drawing.
    pub fn from_paths(paths: &[&str]) -> Option<Icon> {
        Icon::ALL.into_iter().find(|icon| icon.paths() == paths)
    }

    /// The path data: one or more `d` values of `<path>` elements.
    pub fn paths(self) -> &'static [&'static str] {
        match self {
            // Lucide's apple.
            Icon::Apple => &[
                "M12 6.528V3a1 1 0 0 1 1-1",
                "M18.237 21A15 15 0 0 0 22 11a6 6 0 0 0-10-4.472A6 6 0 0 0 2 11a15.1 15.1 0 0 0 3.763 10 3 3 0 0 0 3.648.648 5.5 5.5 0 0 1 5.178 0A3 3 0 0 0 18.237 21",
            ],
            Icon::ArrowDown => &["M12 5v14M19 12l-7 7-7-7"],
            // The arrow stops above the first of the two lines.
            Icon::ArrowDownToLines => &["M12 3v10", "M8 9l4 4 4-4", "M5 17h14", "M5 21h14"],
            // The arrow's tip stops short of the bar.
            Icon::ArrowRightToBar => &["M3 12h13", "M11 7l5 5-5 5", "M20 5v14"],
            Icon::ArrowUp => &["M12 19V5M5 12l7-7 7 7"],
            // A long chevron: the way back to the page before.
            Icon::Back => &["M15 5l-7 7 7 7"],
            // Lucide's shopping-basket.
            Icon::Basket => &[
                "M15 11l-1 9",
                "M19 11l-4-7",
                "M2 11h20",
                "M3.5 11l1.6 7.4a2 2 0 0 0 2 1.6h9.8a2 2 0 0 0 2-1.6l1.7-7.4",
                "M4.5 15.5h15",
                "M5 11l4-7",
                "M9 11l1 9",
            ],
            // Lucide's bean.
            Icon::Bean => &[
                "M10.165 6.598C9.954 7.478 9.64 8.36 9 9s-1.521.954-2.402 1.165A6 6 0 0 0 8 22c7.732 0 14-6.268 14-14a6 6 0 0 0-11.835-1.402",
                "M5.341 10.62a4 4 0 1 0 5.279-5.28",
            ],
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
            // Lucide's cake.
            Icon::Cake => &[
                "M20 21v-8a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8",
                "M4 16s.5-1 2-1 2.5 2 4 2 2.5-2 4-2 2.5 2 4 2 2-1 2-1",
                "M2 21h20",
                "M7 8v3",
                "M12 8v3",
                "M17 8v3",
                "M7 4h.01",
                "M12 4h.01",
                "M17 4h.01",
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
            // Lucide's carrot.
            Icon::Carrot => &[
                "M15 16a1 1 0 0 0-7-7q-4 4-5.987 12.385a.5.5 0 0 0 .602.602Q11 20 15 16l-3-3",
                "M15 9q4 4 7 0-3-4-7 0 4-4 0-7-4 3 0 7",
                "M8 15l-2.58-2.58",
            ],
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
            // Lucide's coffee.
            Icon::Coffee => &[
                "M10 2v2",
                "M14 2v2",
                "M16 8a1 1 0 0 1 1 1v8a4 4 0 0 1-4 4H7a4 4 0 0 1-4-4V9a1 1 0 0 1 1-1h14a4 4 0 1 1 0 8h-1",
                "M6 2v2",
            ],
            Icon::Copy => &[
                "M11 9h9a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-9a2 2 0 0 1-2-2v-9a2 2 0 0 1 2-2z",
                "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1",
            ],
            // Lucide's cup-soda.
            Icon::Cup => &[
                "M6 8l1.75 12.28a2 2 0 0 0 2 1.72h4.54a2 2 0 0 0 2-1.72L18 8",
                "M5 8h14",
                "M7 15a6.47 6.47 0 0 1 5 0 6.47 6.47 0 0 0 5 0",
                "M12 8l1-6h2",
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
            // Lucide's droplet.
            Icon::Droplet => &[
                "M12 22a7 7 0 0 0 7-7c0-2-1-3.9-3-5.5s-3.5-4-4-6.5c-.5 2.5-2 4.9-4 6.5S5 13 5 15a7 7 0 0 0 7 7",
            ],
            // Lucide's drumstick.
            Icon::Drumstick => &[
                "M15.4 15.63a7.875 6 135 1 1 6.23-6.23 4.5 3.43 135 0 0-6.23 6.23",
                "M8.29 12.71l-2.6 2.6a2.5 2.5 0 1 0-1.65 4.65A2.5 2.5 0 1 0 8.7 18.3l2.59-2.59",
            ],
            // A pencil.
            Icon::Edit => &["M4 20h4L19 9l-4-4L4 16z", "M13.5 6.5l4 4"],
            // Lucide's egg.
            Icon::Egg => &["M12 2C8 2 4 8 4 14a8 8 0 0 0 16 0c0-6-4-12-8-12"],
            Icon::External => {
                &["M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6M15 3h6v6M10 14L21 3"]
            }
            // Lucide's fish.
            Icon::Fish => &[
                "M6.5 12c.94-3.46 4.94-6 8.5-6s6.06 2.54 7 6c-.94 3.47-3.44 6-7 6s-7.56-2.53-8.5-6",
                "M18 12v.5",
                "M16 17.93a9.77 9.77 0 0 1 0-11.86",
                "M7 10.67C7 8 5.58 5.97 2.73 5.5c-1 1.5-1 5 .23 6.5-1.24 1.5-1.24 5-.23 6.5C5.58 18.03 7 16 7 13.33",
                "M10.46 7.26C10.2 5.88 9.17 4.24 8 3h5.8a2 2 0 0 1 1.98 1.67l.23 1.4",
                "M16.01 17.93l-.23 1.4A2 2 0 0 1 13.8 21H9.5a5.96 5.96 0 0 0 1.49-3.98",
            ],
            // A flame: a rounded body and a notch on its left, drawn for the set.
            Icon::Flame => &[
                "M12 2c.5 4 5 6.5 5 12a5 5 0 0 1-10 0c0-2.2.9-3.8 2-5c.2 1.6.9 2.5 2 3c-.5-3.5-.5-6.5 1-10z",
            ],
            // Lucide's refrigerator.
            Icon::Fridge => &[
                "M5 6a4 4 0 0 1 4-4h6a4 4 0 0 1 4 4v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2z",
                "M5 10h14",
                "M15 7v6",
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
            // Lucide's ice-cream-cone.
            Icon::IceCream => &[
                "M7 11l4.08 10.35a1 1 0 0 0 1.84 0L17 11",
                "M17 7A5 5 0 0 0 7 7",
                "M17 7a2 2 0 0 1 0 4H7a2 2 0 0 1 0-4",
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
            Icon::Maximize => &[
                "M8 3H5a2 2 0 0 0-2 2v3",
                "M21 8V5a2 2 0 0 0-2-2h-3",
                "M16 21h3a2 2 0 0 0 2-2v-3",
                "M3 16v3a2 2 0 0 0 2 2h3",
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
            // Lucide's milk.
            Icon::Milk => &[
                "M8 2h8",
                "M9 2v2.789a4 4 0 0 1-.672 2.219l-.656.984A4 4 0 0 0 7 10.212V20a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2v-9.789a4 4 0 0 0-.672-2.219l-.656-.984A4 4 0 0 1 15 4.788V2",
                "M7 15a6.47 6.47 0 0 1 5 0 6.47 6.47 0 0 0 5 0",
            ],
            Icon::Minimize => &[
                "M8 3v3a2 2 0 0 1-2 2H3",
                "M21 8h-3a2 2 0 0 1-2-2V3",
                "M16 21v-3a2 2 0 0 1 2-2h3",
                "M3 16h3a2 2 0 0 1 2 2v3",
            ],
            Icon::Minus => &["M5 12h14"],
            // A dial and its needle (Lucide's gauge).
            Icon::Gauge => &["M3.34 19a10 10 0 1 1 17.32 0", "M12 14l4-4"],
            // Feather's moon.
            Icon::Moon => &["M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"],
            // Drawn for the set (Lucide has none): a dome with two spots, on a stem.
            Icon::Mushroom => &[
                "M3 12a9 9 0 0 1 18 0z",
                "M9 12v5a3 3 0 0 0 6 0v-5",
                "M8 8.5h.01",
                "M13 6.5h.01",
                "M16 9.5h.01",
            ],
            // Lucide's nut.
            Icon::Nut => &[
                "M16.847 5.847L20 9a7.23 7.23 0 0 1 1.551 7.516C21.241 17.352 21 17.932 21 19v1a1 1 0 0 1-1 1h-1c-1.069 0-1.648.242-2.485.552A7.2 7.2 0 0 1 9.002 20l-3.155-3.153",
                "M18.21 5.43c-1.71.69-5.07 1.07-6.71 1.07.46 1.38.91 2.74.61 4.88a.88.88 0 0 1-.73.74c-1.78.28-3.54-.17-4.88-.62 0 1.64-.38 5-1.07 6.71-.21.52-.82.55-1.17.12A10 10 0 0 1 18.33 4.26c.43.35.4.97-.12 1.17",
                "M4.93 4.93L3 3a.7.7 0 0 1 0-1",
            ],
            // Lucide's package (its polyline written as a path).
            Icon::Package => &[
                "M11 21.73a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73z",
                "M12 22V12",
                "M3.29 7L12 12l8.71-5",
                "M7.5 4.27l9 5.15",
            ],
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
            // Lucide's sandwich (its rect written as a path).
            Icon::Sandwich => &[
                "M2.37 11.223l8.372-6.777a2 2 0 0 1 2.516 0l8.371 6.777",
                "M21 15a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1h-5.25",
                "M3 15a1 1 0 0 0-1 1v2a1 1 0 0 0 1 1h9",
                "M6.67 15l6.13 4.6a2 2 0 0 0 2.8-.4l3.15-4.2",
                "M3 11h18a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1v-2a1 1 0 0 1 1-1z",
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
            // Lucide's shield-check.
            Icon::ShieldCheck => &[
                "M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z",
                "M9 12l2 2 4-4",
            ],
            Icon::SkipBack => &["M19 20L9 12l10-8z", "M5 19V5"],
            // Feather's skip-forward: a triangle and the bar it runs into.
            Icon::SkipForward => &["M5 4l10 8-10 8z", "M19 5v14"],
            // Three sliders: options, settings of one thing.
            Icon::Sliders => &[
                "M4 6h9", "M17 6h3", "M15 4v4", "M4 12h3", "M11 12h9", "M9 10v4", "M4 18h11",
                "M19 18h1", "M17 16v4",
            ],
            // Lucide's snowflake.
            Icon::Snowflake => &[
                "M10 20l-1.25-2.5L6 18",
                "M10 4L8.75 6.5 6 6",
                "M14 20l1.25-2.5L18 18",
                "M14 4l1.25 2.5L18 6",
                "M17 21l-3-6h-4",
                "M17 3l-3 6 1.5 3",
                "M2 12h6.5L10 9",
                "M20 10l-1.5 2 1.5 2",
                "M22 12h-6.5L14 15",
                "M4 10l1.5 2L4 14",
                "M7 21l3-6-1.5-3",
                "M7 3l3 6h4",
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
            // Lucide's soup.
            Icon::Soup => &[
                "M11.248 3c.273.1.808.53.747 1.36-.05.83-.938 1.2-.989 2.02-.06.78.333 1.24.727 1.62",
                "M16.252 3c.268.1.794.53.745 1.36-.06.83-.923 1.2-.993 2.02-.05.78.338 1.24.725 1.62",
                "M19.5 12L22 6",
                "M4 12a1 1 0 0 0-.99 1.133A9 9 0 0 0 12 21a9 9 0 0 0 8.99-7.867A1 1 0 0 0 20 12z",
                "M6.252 3c.268.1.794.53.745 1.36-.06.83-.923 1.2-.993 2.02-.05.78.338 1.24.735 1.62",
                "M7 21h10",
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
            // Feather's sun: a disc and eight short rays.
            Icon::Sun => &[
                "M12 7a5 5 0 1 0 0 10a5 5 0 1 0 0-10z",
                "M12 1v2",
                "M12 21v2",
                "M4.22 4.22l1.42 1.42",
                "M18.36 18.36l1.42 1.42",
                "M1 12h2",
                "M21 12h2",
                "M4.22 19.78l1.42-1.42",
                "M18.36 5.64l1.42-1.42",
            ],
            // Drawn for the set: a disc that looks filled (two rings that meet) and eight long rays.
            Icon::SunBright => &[
                "M12 8.5a3.5 3.5 0 1 0 0 7a3.5 3.5 0 1 0 0-7z",
                "M12 10.5a1.5 1.5 0 1 0 0 3a1.5 1.5 0 1 0 0-3z",
                "M12 .5v4.5",
                "M12 19v4.5",
                "M.5 12h4.5",
                "M19 12h4.5",
                "M3.9 3.9l3.2 3.2",
                "M16.9 16.9l3.2 3.2",
                "M3.9 20.1l3.2-3.2",
                "M16.9 7.1l3.2-3.2",
            ],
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
            // Lucide's utensils.
            Icon::Utensils => &[
                "M3 2v7c0 1.1.9 2 2 2h4a2 2 0 0 0 2-2V2",
                "M7 2v20",
                "M21 15V2a5 5 0 0 0-5 5v6c0 1.1.9 2 2 2zm0 0v7",
            ],
            // Feather's volume-x: the speaker and a cross.
            Icon::VolumeOff => &["M11 5L6 9H2v6h4l5 4V5z", "M23 9l-6 6", "M17 9l6 6"],
            Icon::Warning => &[
                "M10.3 3.9L1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0zM12 9v4M12 17h.01",
            ],
            // Feather's alert-octagon.
            Icon::WarningOctagon => &[
                "M7.86 2h8.28L22 7.86v8.28L16.14 22H7.86L2 16.14V7.86z",
                "M12 8v4",
                "M12 16h.01",
            ],
            // Lucide's wheat.
            Icon::Wheat => &[
                "M2 22L16 8",
                "M3.47 12.53L5 11l1.53 1.53a3.5 3.5 0 0 1 0 4.94L5 19l-1.53-1.53a3.5 3.5 0 0 1 0-4.94",
                "M7.47 8.53L9 7l1.53 1.53a3.5 3.5 0 0 1 0 4.94L9 15l-1.53-1.53a3.5 3.5 0 0 1 0-4.94",
                "M11.47 4.53L13 3l1.53 1.53a3.5 3.5 0 0 1 0 4.94L13 11l-1.53-1.53a3.5 3.5 0 0 1 0-4.94",
                "M20 2h2v2a4 4 0 0 1-4 4h-2V6a4 4 0 0 1 4-4",
                "M11.47 17.47L13 19l-1.53 1.53a3.5 3.5 0 0 1-4.94 0L5 19l1.53-1.53a3.5 3.5 0 0 1 4.94 0",
                "M15.47 13.47L17 15l-1.53 1.53a3.5 3.5 0 0 1-4.94 0L9 15l1.53-1.53a3.5 3.5 0 0 1 4.94 0",
                "M19.47 9.47L21 11l-1.53 1.53a3.5 3.5 0 0 1-4.94 0L13 11l1.53-1.53a3.5 3.5 0 0 1 4.94 0",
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
            Icon::Apple => 0,
            Icon::ArrowDown => 1,
            Icon::ArrowDownToLines => 2,
            Icon::ArrowRightToBar => 3,
            Icon::ArrowUp => 4,
            Icon::Back => 5,
            Icon::Basket => 6,
            Icon::Bean => 7,
            Icon::Book => 8,
            Icon::Bottle => 9,
            Icon::Branch => 10,
            Icon::Broom => 11,
            Icon::Bulb => 12,
            Icon::Cake => 13,
            Icon::Calendar => 14,
            Icon::Camera => 15,
            Icon::Canister => 16,
            Icon::Carrot => 17,
            Icon::Cart => 18,
            Icon::Check => 19,
            Icon::ChevronDown => 20,
            Icon::ChevronLeft => 21,
            Icon::ChevronRight => 22,
            Icon::ChevronsRight => 23,
            Icon::Clear => 24,
            Icon::Clock => 25,
            Icon::Close => 26,
            Icon::CloudOff => 27,
            Icon::Coffee => 28,
            Icon::Copy => 29,
            Icon::Cup => 30,
            Icon::Database => 31,
            Icon::DotsHorizontal => 32,
            Icon::DotsVertical => 33,
            Icon::Download => 34,
            Icon::Droplet => 35,
            Icon::Drumstick => 36,
            Icon::Edit => 37,
            Icon::Egg => 38,
            Icon::External => 39,
            Icon::Fish => 40,
            Icon::Flame => 41,
            Icon::Fridge => 42,
            Icon::Gear => 43,
            Icon::Gem => 44,
            Icon::Heart => 45,
            Icon::IceCream => 46,
            Icon::Image => 47,
            Icon::Info => 48,
            Icon::Leaf => 49,
            Icon::Lock => 50,
            Icon::MapPin => 51,
            Icon::Maximize => 52,
            Icon::Menu => 53,
            Icon::MessageCircle => 54,
            Icon::MessageSquare => 55,
            Icon::Microphone => 56,
            Icon::Milk => 57,
            Icon::Minimize => 58,
            Icon::Minus => 59,
            Icon::Mushroom => 60,
            Icon::Nut => 61,
            Icon::Package => 62,
            Icon::Pause => 63,
            Icon::Pen => 64,
            Icon::People => 65,
            Icon::Person => 66,
            Icon::Pin => 67,
            Icon::Play => 68,
            Icon::Plus => 69,
            Icon::Pot => 70,
            Icon::Refresh => 71,
            Icon::RefreshCheck => 72,
            Icon::Sandwich => 73,
            Icon::Scale => 74,
            Icon::Search => 75,
            Icon::Send => 76,
            Icon::Shaker => 77,
            Icon::ShieldCheck => 78,
            Icon::SkipBack => 79,
            Icon::SkipForward => 80,
            Icon::Sliders => 81,
            Icon::Snowflake => 82,
            Icon::SoundFile => 83,
            Icon::Soup => 84,
            Icon::Spark => 85,
            Icon::Speaker => 86,
            Icon::Star => 87,
            Icon::Stop => 88,
            Icon::Swap => 89,
            Icon::Timer => 90,
            Icon::Trash => 91,
            Icon::Trophy => 92,
            Icon::Utensils => 93,
            Icon::VolumeOff => 94,
            Icon::Warning => 95,
            Icon::WarningOctagon => 96,
            Icon::Wheat => 97,
            Icon::Moon => 98,
            Icon::Sun => 99,
            Icon::SunBright => 100,
            Icon::Gauge => 101,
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

    /// The icons of 0.8.0: named by what is drawn.
    const NEW_IN_0_8: [Icon; 23] = [
        Icon::Utensils,
        Icon::Soup,
        Icon::Carrot,
        Icon::Sandwich,
        Icon::Coffee,
        Icon::IceCream,
        Icon::Cake,
        Icon::Wheat,
        Icon::Cup,
        Icon::Droplet,
        Icon::ShieldCheck,
        Icon::Snowflake,
        Icon::Fridge,
        Icon::Package,
        Icon::Basket,
        Icon::Apple,
        Icon::Fish,
        Icon::Drumstick,
        Icon::Milk,
        Icon::Egg,
        Icon::Nut,
        Icon::Bean,
        Icon::Mushroom,
    ];

    /// The icons of 0.11.0: named by what is drawn.
    const NEW_IN_0_11: [Icon; 3] = [Icon::Sun, Icon::SunBright, Icon::Moon];

    /// The icons of 0.12.0: named by what is drawn.
    const NEW_IN_0_12: [Icon; 1] = [Icon::Gauge];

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
    fn the_icons_of_0_8_are_in_the_set_and_on_the_grid() {
        for icon in NEW_IN_0_8 {
            assert!(Icon::ALL.contains(&icon), "{icon:?} not in ALL");
            assert!(
                !NEW_IN_0_5.contains(&icon) && !NEW_IN_0_6.contains(&icon),
                "{icon:?} is older"
            );
            for d in icon.paths() {
                for (x, y) in end_points(d) {
                    assert!(
                        (0.0..=24.0).contains(&x) && (0.0..=24.0).contains(&y),
                        "{icon:?} leaves the 24 px grid at ({x}, {y}): {d}"
                    );
                }
            }
        }
        let distinct: std::collections::HashSet<Icon> = NEW_IN_0_8.into_iter().collect();
        assert_eq!(distinct.len(), NEW_IN_0_8.len(), "an icon listed twice");
        assert_eq!(
            Icon::ALL.len(),
            70 + NEW_IN_0_8.len() + 5 + NEW_IN_0_11.len() + NEW_IN_0_12.len()
        );
    }

    #[test]
    fn the_icons_of_0_11_are_in_the_set_and_on_the_grid() {
        for icon in NEW_IN_0_11 {
            assert!(Icon::ALL.contains(&icon), "{icon:?} not in ALL");
            assert!(
                !NEW_IN_0_5.contains(&icon)
                    && !NEW_IN_0_6.contains(&icon)
                    && !NEW_IN_0_8.contains(&icon),
                "{icon:?} is older"
            );
            for d in icon.paths() {
                for (x, y) in end_points(d) {
                    assert!(
                        (0.0..=24.0).contains(&x) && (0.0..=24.0).contains(&y),
                        "{icon:?} leaves the 24 px grid at ({x}, {y}): {d}"
                    );
                }
            }
        }
        // The bright sun is told from the sun by its drawing: a solid disc and longer rays.
        let longest = |icon: Icon| {
            icon.paths()
                .iter()
                .skip(1)
                .map(|d| {
                    let ends = end_points(d);
                    let (a, b) = (ends[0], ends[ends.len() - 1]);
                    (a.0 - b.0).hypot(a.1 - b.1)
                })
                .fold(0.0_f64, f64::max)
        };
        assert!(Icon::SunBright.paths().len() > Icon::Sun.paths().len());
        assert!(longest(Icon::SunBright) > longest(Icon::Sun) + 2.0);
    }

    #[test]
    fn the_icons_of_0_12_are_in_the_set_and_on_the_grid() {
        for icon in NEW_IN_0_12 {
            assert!(Icon::ALL.contains(&icon), "{icon:?} not in ALL");
            assert!(!NEW_IN_0_11.contains(&icon), "{icon:?} is older");
            for d in icon.paths() {
                for (x, y) in end_points(d) {
                    assert!(
                        (0.0..=24.0).contains(&x) && (0.0..=24.0).contains(&y),
                        "{icon:?} leaves the 24 px grid at ({x}, {y}): {d}"
                    );
                }
            }
        }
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
    fn lucides_notice_keeps_its_licence_and_names_the_icons_taken() {
        let source = include_str!("icon.rs");
        for line in [
            "//! > ISC License",
            "//! > Copyright (c) 2026 Lucide Icons and Contributors",
            "//! > purpose with or without fee is hereby granted, provided that the above",
            "//! > copyright notice and this permission notice appear in all copies.",
        ] {
            assert!(source.contains(line), "the module doc lost {line:?}");
        }
        let doc: Vec<&str> = source
            .lines()
            .filter_map(|line| line.strip_prefix("//!"))
            .map(str::trim)
            .collect();
        let doc = doc.join(" ");
        for name in [
            "cup (cup-soda)",
            "fridge (refrigerator)",
            "Lucide has no mushroom",
        ] {
            assert!(doc.contains(name), "the Lucide list lost {name:?}");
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

    #[test]
    fn every_icon_has_its_own_name_that_the_usage_log_can_write() {
        let mut seen = BTreeSet::new();
        for icon in Icon::ALL {
            let name = icon.name();
            assert!(seen.insert(name), "{name} twice");
            assert!(
                !name.is_empty()
                    && name.len() <= 24
                    && name
                        .bytes()
                        .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-')),
                "{name}"
            );
            // The name says the variant: no arm of `name` can be another icon's.
            let mut kebab = String::new();
            for (i, c) in format!("{icon:?}").char_indices() {
                if c.is_ascii_uppercase() && i > 0 {
                    kebab.push('-');
                }
                kebab.push(c.to_ascii_lowercase());
            }
            assert_eq!(name, kebab);
            assert_eq!(Icon::parse_name(name), Some(icon));
        }
        assert_eq!(Icon::DotsHorizontal.name(), "dots-horizontal");
        assert_eq!(Icon::parse_name("Apple"), None);
        assert_eq!(Icon::parse_name(""), None);
    }

    #[test]
    fn an_icon_is_found_by_all_its_paths() {
        for icon in Icon::ALL {
            assert_eq!(Icon::from_paths(icon.paths()), Some(icon), "{icon:?}");
        }
        // Two pairs share their first path, so one path does not name an icon.
        for (one, other) in [
            (Icon::DotsHorizontal, Icon::DotsVertical),
            (Icon::Speaker, Icon::VolumeOff),
        ] {
            assert_eq!(one.paths()[0], other.paths()[0]);
            assert_eq!(Icon::from_paths(&other.paths()[..1]), None);
        }
        assert_eq!(Icon::from_paths(&[]), None);
        assert_eq!(Icon::from_paths(&["M0 0"]), None);
    }
}

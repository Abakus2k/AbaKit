//! Where something is, as the log says it: a zone of the page, a block in it and a control in that,
//! each a fixed word with a number, `sheet1/form1/button2`. No class name, id or text of a page.

use super::words::words;

words! {
    /// The part of the page. Only a sheet, a menu and the full-screen pictures have a number.
    Zone {
        Bar = "bar", More = "more", Side = "side", Strip = "strip", Head = "head", Main = "main",
        Sheet = "sheet", Menu = "menu", Viewer = "viewer", Toast = "toast", Dock = "dock",
    }
    /// The block in a zone, always numbered.
    Block { Card = "card", Form = "form", Table = "table", List = "list", Fold = "fold", Tabs = "tabs" }
    /// The kind of a control.
    Kind {
        Button = "button", IconButton = "iconbutton", Link = "link", Tab = "tab", Chip = "chip",
        Switch = "switch", Check = "check", Radio = "radio", Select = "select", Slider = "slider",
        Stepper = "stepper", Row = "row", Tile = "tile", Fold = "fold", Picture = "picture",
        Text = "text", Number = "number", Date = "date", File = "file", Hold = "hold",
    }
    /// The variant of a button.
    Variant {
        Primary = "primary", Danger = "danger", Ghost = "ghost", DangerText = "danger-text",
        Practice = "practice",
    }
    /// What lay where a press hit nothing pressable.
    Lay {
        Text = "text", Picture = "picture", Row = "row", Badge = "badge", Card = "card",
        Empty = "empty",
    }
}

/// The side navigation: from this window width on, what [`ZONES`] calls the bar is [`Zone::Side`].
pub const SIDE_FROM: u32 = 900;

// The tables of the kit's markup: which element is which word. The capture walks from the pressed
// element outwards and takes, per element, the first selector of a table that matches it. A
// selector uses classes, elements, `type` and `role` only, and no class name is ever put out. The
// script of server pages has a copy, which a test holds to these.

/// The zone is that of the nearest element that matches, else [`Zone::Main`]. A match for
/// [`Zone::Head`] inside a sheet is passed over (the sheet is the zone there), and
/// [`Zone::Bar`] is [`Zone::Side`] from [`SIDE_FROM`] on. A zone with a number counts the
/// elements that match the same selector, in the page's order.
pub const ZONES: &[(&str, Zone)] = &[
    ("dialog.sheet", Zone::Sheet),
    ("dialog.photos-full", Zone::Viewer),
    (".menu-list", Zone::Menu),
    (".nav-more-list", Zone::More),
    (".toasts", Zone::Toast),
    (".dock", Zone::Dock),
    (".fab", Zone::Dock),
    (".shell-strip", Zone::Strip),
    (".strip", Zone::Strip),
    ("nav.nav", Zone::Bar),
    (".page-head", Zone::Head),
    (".sheet-head", Zone::Head),
];

/// The block is that of the nearest element inside the zone that matches. Its number counts the
/// blocks of the same word in the zone, in the page's order.
pub const BLOCKS: &[(&str, Block)] = &[
    (".card", Block::Card),
    (".settings-section", Block::Card),
    ("form:not(.btn-form)", Block::Form),
    ("table", Block::Table),
    (".rows", Block::List),
    (".tiles", Block::List),
    (".log-lines", Block::List),
    (".lamps", Block::List),
    (".day-groups", Block::List),
    (".photo-strip", Block::List),
    ("ul:not(.nav-list)", Block::List),
    ("ol", Block::List),
    ("details:not(.menu):not(.nav-more-menu)", Block::Fold),
    ("[role=tablist]", Block::Tabs),
];

/// The kind of a pressed or changed control. A `button` that matches nothing else is a button, an
/// `a` a link. The number of the control counts the elements of the same word in its block (in the
/// zone without a block).
pub const KINDS: &[(&str, Kind)] = &[
    ("[role=switch]", Kind::Switch),
    ("label.toggle", Kind::Switch),
    (".hold-btn", Kind::Hold),
    (".chip", Kind::Chip),
    (".chip-input", Kind::Chip),
    (".chip-remove", Kind::Chip),
    ("[role=tab]", Kind::Tab),
    ("a.nav-link", Kind::Tab),
    ("summary.nav-link", Kind::Tab),
    (".row-main", Kind::Row),
    (".tile", Kind::Tile),
    (".photos-open", Kind::Picture),
    (".photo-strip-item a", Kind::Picture),
    (".stepper button", Kind::Stepper),
    (".segmented button", Kind::Radio),
    ("[role=radio]", Kind::Radio),
    ("input[type=radio]", Kind::Radio),
    ("label.radio-card", Kind::Radio),
    ("label.star", Kind::Radio),
    ("[role=checkbox]", Kind::Check),
    ("input[type=checkbox]", Kind::Check),
    ("label.check-line", Kind::Check),
    ("select", Kind::Select),
    ("input[type=range]", Kind::Slider),
    ("input[type=file]", Kind::File),
    ("label.file-btn", Kind::File),
    ("label.file-drop-zone", Kind::File),
    ("input[type=date]", Kind::Date),
    ("input[type=time]", Kind::Date),
    ("input[type=datetime-local]", Kind::Date),
    ("input[type=month]", Kind::Date),
    ("input[type=week]", Kind::Date),
    ("input[type=number]", Kind::Number),
    ("input[role=spinbutton]", Kind::Number),
    ("input[type=submit]", Kind::Button),
    ("input[type=button]", Kind::Button),
    ("input[type=reset]", Kind::Button),
    ("input", Kind::Text),
    ("textarea", Kind::Text),
    (".icon-btn", Kind::IconButton),
    ("summary", Kind::Fold),
    (".btn", Kind::Button),
    ("button", Kind::Button),
    ("[role=button]", Kind::Button),
    ("a", Kind::Link),
];

/// The variant of a button; without a match it has none.
pub const VARIANTS: &[(&str, Variant)] = &[
    (".danger-text", Variant::DangerText),
    (".danger", Variant::Danger),
    (".primary", Variant::Primary),
    (".ghost", Variant::Ghost),
    (".practice", Variant::Practice),
];

/// What lay where a press hit nothing pressable: that of the nearest element that matches, up to
/// the zone; else [`Lay::Empty`].
pub const LAYS: &[(&str, Lay)] = &[
    (".badge", Lay::Badge),
    ("img", Lay::Picture),
    (".avatar", Lay::Picture),
    ("p", Lay::Text),
    ("span", Lay::Text),
    ("h1", Lay::Text),
    ("h2", Lay::Text),
    ("h3", Lay::Text),
    ("h4", Lay::Text),
    ("dt", Lay::Text),
    ("dd", Lay::Text),
    ("label", Lay::Text),
    (".row", Lay::Row),
    ("tr", Lay::Row),
    (".card", Lay::Card),
];

/// The highest number of a place.
const HIGHEST: u8 = 99;

/// What a place ends in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Last {
    Nothing,
    Control(Kind, u8),
    Lay(Lay),
}

/// A place: a zone, maybe a block, maybe a control (or, where a press hit nothing, what lay
/// there). `Place::zone(Zone::Sheet, 1).block(Block::Form, 1).control(Kind::Button, 2)` is
/// `sheet1/form1/button2`. Numbers run from 1 to 99; one outside is brought to the nearest.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Place {
    zone: Zone,
    /// 0 where the zone has no number.
    number: u8,
    block: Option<(Block, u8)>,
    last: Last,
}

fn number_in_range(number: u32) -> u8 {
    number.clamp(1, u32::from(HIGHEST)) as u8
}

impl Zone {
    /// Whether places in this zone say which one: there can be several.
    pub fn is_numbered(self) -> bool {
        matches!(self, Zone::Sheet | Zone::Menu | Zone::Viewer)
    }
}

impl Place {
    /// A zone alone; `number` counts only for a sheet, a menu and the full-screen pictures.
    pub fn zone(zone: Zone, number: u32) -> Place {
        Place {
            zone,
            number: if zone.is_numbered() {
                number_in_range(number)
            } else {
                0
            },
            block: None,
            last: Last::Nothing,
        }
    }

    /// The same place in a block of its zone.
    pub fn block(mut self, block: Block, number: u32) -> Place {
        self.block = Some((block, number_in_range(number)));
        self
    }

    /// The same place, ending in a control. A fold outside a block is the fold block itself: the
    /// two would read the same.
    pub fn control(mut self, kind: Kind, number: u32) -> Place {
        let number = number_in_range(number);
        if kind == Kind::Fold && self.block.is_none() {
            self.block = Some((Block::Fold, number));
            self.last = Last::Nothing;
        } else {
            self.last = Last::Control(kind, number);
        }
        self
    }

    /// The same place, ending in what lay there.
    pub fn lay(mut self, lay: Lay) -> Place {
        self.last = Last::Lay(lay);
        self
    }

    /// The zone of the place.
    pub fn zone_of(self) -> Zone {
        self.zone
    }

    pub(crate) fn has_control(self) -> bool {
        matches!(self.last, Last::Control(..))
    }

    pub(crate) fn has_lay(self) -> bool {
        matches!(self.last, Last::Lay(_))
    }

    /// The place without what it ends in.
    pub(crate) fn without_end(mut self) -> Place {
        self.last = Last::Nothing;
        self
    }

    /// Whether `other` lies in this place: the same zone, and the same block and control where
    /// this one names them.
    pub(crate) fn holds(self, other: Place) -> bool {
        self.zone == other.zone
            && self.number == other.number
            && (self.block.is_none() || self.block == other.block)
            && (self.last == Last::Nothing || self.last == other.last)
    }

    /// The place as the strict level writes it: the number of a block, and of a control inside a
    /// list or a table, is rounded down to 1, 2, 6 or 21, so it does not tell which entry it was.
    pub fn strict(mut self) -> Place {
        fn down(number: u8) -> u8 {
            match number {
                0 | 1 => 1,
                2..=5 => 2,
                6..=20 => 6,
                _ => 21,
            }
        }
        if let Some((block, number)) = self.block {
            self.block = Some((block, down(number)));
            if let Last::Control(kind, end) = self.last
                && matches!(block, Block::List | Block::Table)
            {
                self.last = Last::Control(kind, down(end));
            }
        }
        self
    }

    /// The text of the place.
    pub fn write(self) -> String {
        let mut out = String::from(self.zone.word());
        if self.number > 0 {
            out.push_str(&self.number.to_string());
        }
        if let Some((block, number)) = self.block {
            out.push('/');
            out.push_str(block.word());
            out.push_str(&number.to_string());
        }
        match self.last {
            Last::Nothing => {}
            Last::Control(kind, number) => {
                out.push('/');
                out.push_str(kind.word());
                out.push_str(&number.to_string());
            }
            Last::Lay(lay) => {
                out.push('/');
                out.push_str(lay.word());
            }
        }
        out
    }

    /// The way back from [`write`](Self::write); `None` for any other text.
    pub fn parse(text: &str) -> Option<Place> {
        let mut parts = text.split('/');
        let (word, number) = split(parts.next()?)?;
        let zone = Zone::parse(word)?;
        if zone.is_numbered() != (number > 0) {
            return None;
        }
        let mut place = Place {
            zone,
            number,
            block: None,
            last: Last::Nothing,
        };
        let mut part = parts.next();
        // A block comes first; `fold3` alone is the block, not a control.
        if let Some((word, number)) = part.and_then(split)
            && let Some(block) = Block::parse(word)
            && number > 0
        {
            place.block = Some((block, number));
            part = parts.next();
        }
        if let Some(end) = part {
            let (word, number) = split(end)?;
            place.last = if number > 0 {
                Last::Control(Kind::parse(word)?, number)
            } else {
                Last::Lay(Lay::parse(word)?)
            };
        }
        parts.next().is_none().then_some(place)
    }
}

/// A part of a place as its word and its number (0 without one). The number has no leading zero
/// and is at most 99.
fn split(part: &str) -> Option<(&str, u8)> {
    let at = part
        .bytes()
        .position(|b| b.is_ascii_digit())
        .unwrap_or(part.len());
    let (word, digits) = part.split_at(at);
    if digits.is_empty() {
        return Some((word, 0));
    }
    let plain = digits.len() <= 2 && !digits.starts_with('0');
    let number = digits.parse::<u8>().ok()?;
    plain.then_some((word, number))
}

impl std::fmt::Debug for Place {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Place({})", self.write())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_written_and_read_back() {
        let sheet = Place::zone(Zone::Sheet, 1);
        for (place, text) in [
            (Place::zone(Zone::Main, 7), "main"),
            (sheet, "sheet1"),
            (sheet.block(Block::Form, 1), "sheet1/form1"),
            (
                sheet.block(Block::Form, 1).control(Kind::Button, 2),
                "sheet1/form1/button2",
            ),
            (Place::zone(Zone::Bar, 0).control(Kind::Tab, 3), "bar/tab3"),
            (
                Place::zone(Zone::Main, 0).control(Kind::Fold, 2),
                "main/fold2",
            ),
            (
                Place::zone(Zone::Main, 0)
                    .block(Block::Fold, 2)
                    .control(Kind::Fold, 1),
                "main/fold2/fold1",
            ),
            (
                Place::zone(Zone::Main, 0)
                    .block(Block::Card, 2)
                    .lay(Lay::Text),
                "main/card2/text",
            ),
            (Place::zone(Zone::Main, 0).lay(Lay::Card), "main/card"),
            (Place::zone(Zone::Menu, 500), "menu99"),
        ] {
            assert_eq!(place.write(), text);
            assert_eq!(Place::parse(text), Some(place), "{text}");
        }
    }

    #[test]
    fn other_texts_are_no_place() {
        for bad in [
            "",
            "page",
            "Main",
            "main1",
            "sheet",
            "sheet0",
            "sheet01",
            "sheet100",
            "main/",
            "main/card",
            "main/card1/",
            "main/card1/card1",
            "main/button",
            "main/card1/button2/button1",
            "main/button2/button1",
            "main/card1/form1/button1",
            "main/nothing",
            "main/card1/knob1",
            "main/w\u{e4}rm",
        ] {
            // `main/card` is what lay there; the others are nothing.
            if bad == "main/card" {
                assert!(Place::parse(bad).is_some_and(Place::has_lay));
            } else {
                assert_eq!(Place::parse(bad), None, "{bad}");
            }
        }
    }

    #[test]
    fn strict_rounds_blocks_and_the_entries_of_lists_and_tables() {
        for (full, strict) in [
            ("main/card1/button7", "main/card1/button7"),
            ("main/card5/button7", "main/card2/button7"),
            ("main/card6", "main/card6"),
            ("main/card20", "main/card6"),
            ("main/card21", "main/card21"),
            ("main/card99/button99", "main/card21/button99"),
            ("main/list2/row1", "main/list2/row1"),
            ("main/list2/row2", "main/list2/row2"),
            ("main/list2/row5", "main/list2/row2"),
            ("main/list2/row6", "main/list2/row6"),
            ("sheet3/table4/button30", "sheet3/table2/button21"),
            ("main/button30", "main/button30"),
            ("main/fold9", "main/fold6"),
        ] {
            let place = Place::parse(full).expect(full);
            assert_eq!(place.strict().write(), strict, "{full}");
            // Rounding twice changes nothing: the receiver rounds what a page rounded.
            assert_eq!(place.strict().strict(), place.strict(), "{full}");
        }
    }

    /// Every selector of the five tables.
    fn selectors() -> Vec<&'static str> {
        ZONES
            .iter()
            .map(|t| t.0)
            .chain(BLOCKS.iter().map(|t| t.0))
            .chain(KINDS.iter().map(|t| t.0))
            .chain(VARIANTS.iter().map(|t| t.0))
            .chain(LAYS.iter().map(|t| t.0))
            .collect()
    }

    #[test]
    fn a_selector_reads_classes_elements_type_and_role_only() {
        for selector in selectors() {
            let mut rest = selector;
            while let Some(open) = rest.find('[') {
                let inside = &rest[open + 1..];
                assert!(
                    inside.starts_with("type=") || inside.starts_with("role="),
                    "{selector}"
                );
                rest = inside;
            }
            assert!(
                !selector.contains(['#', '*', '>', '+', '~', ',']),
                "{selector}"
            );
        }
    }

    #[test]
    fn every_class_of_the_tables_is_in_the_kit_s_markup() {
        let css = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/aba-theme.css"
        ))
        .expect("the stylesheet");
        let ends = |c: char| !(c.is_ascii_alphanumeric() || c == '-');
        for selector in selectors() {
            for part in selector.split('.').skip(1) {
                let class = part.split(ends).next().unwrap_or_default();
                let styled = css
                    .match_indices(&format!(".{class}"))
                    .any(|(at, found)| css[at + found.len()..].starts_with(ends));
                assert!(styled, "{selector}: .{class} is not in the stylesheet");
            }
        }
    }

    #[test]
    fn the_tables_name_every_zone_block_kind_variant_and_lay() {
        // Main is what is left, side is the bar in a wide window, and a list of the More tab is
        // found by its own class.
        for zone in Zone::ALL {
            let named = ZONES.iter().any(|t| t.1 == *zone);
            assert_eq!(named, !matches!(zone, Zone::Main | Zone::Side), "{zone:?}");
        }
        for block in Block::ALL {
            assert!(BLOCKS.iter().any(|t| t.1 == *block), "{block:?}");
        }
        for kind in Kind::ALL {
            assert!(KINDS.iter().any(|t| t.1 == *kind), "{kind:?}");
        }
        for variant in Variant::ALL {
            assert!(VARIANTS.iter().any(|t| t.1 == *variant), "{variant:?}");
        }
        for lay in Lay::ALL {
            assert_eq!(
                LAYS.iter().any(|t| t.1 == *lay),
                *lay != Lay::Empty,
                "{lay:?}"
            );
        }
    }
}

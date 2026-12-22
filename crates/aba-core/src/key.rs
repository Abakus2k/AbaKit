//! A colour key: what a swatch beside a text stands for, outside a chart (0.11.0). The Leptos
//! `ColorKey` and the maud `ColorKey` draw the same list from these types.
//!
//! A swatch's colour is a chart series slot or a tone; its shape is solid, dashed or outline, so
//! two entries of one kind of colour are still told apart without it.

use crate::chart::Slot;

/// The colour of a key entry: a series slot of the charts, or a tone with a meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyColor {
    /// The colour of a chart series ([`Slot`]; `Slot::nth(0)` is the first series).
    Series(Slot),
    /// Fine, done.
    Ok,
    /// Take care.
    Warn,
    /// Wrong, over.
    Danger,
    /// Something to know.
    Info,
}

impl KeyColor {
    /// The class on the swatch: `s-N` for a series (the chart stylesheet colours it), `key-ok`,
    /// `key-warn`, `key-danger` or `key-info` for a tone.
    pub fn class(self) -> String {
        match self {
            KeyColor::Series(slot) => slot.class(),
            KeyColor::Ok => "key-ok".to_string(),
            KeyColor::Warn => "key-warn".to_string(),
            KeyColor::Danger => "key-danger".to_string(),
            KeyColor::Info => "key-info".to_string(),
        }
    }
}

/// The shape of a key entry's swatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KeyMark {
    /// A filled block.
    #[default]
    Solid,
    /// A broken line.
    Dashed,
    /// An empty box.
    Outline,
}

impl KeyMark {
    /// The class on the swatch.
    pub const fn class(self) -> &'static str {
        match self {
            KeyMark::Solid => "solid",
            KeyMark::Dashed => "dashed",
            KeyMark::Outline => "outline",
        }
    }
}

/// One entry of a colour key: a swatch and the text that says what it stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyEntry {
    /// What the swatch stands for.
    pub text: String,
    /// The swatch's colour.
    pub color: KeyColor,
    /// The swatch's shape.
    pub mark: KeyMark,
}

impl KeyEntry {
    /// A solid swatch of `color` named `text`.
    pub fn new(text: impl Into<String>, color: KeyColor) -> KeyEntry {
        KeyEntry {
            text: text.into(),
            color,
            mark: KeyMark::Solid,
        }
    }

    /// The same entry with a broken line for a swatch.
    pub fn dashed(self) -> KeyEntry {
        KeyEntry {
            mark: KeyMark::Dashed,
            ..self
        }
    }

    /// The same entry with an empty box for a swatch.
    pub fn outline(self) -> KeyEntry {
        KeyEntry {
            mark: KeyMark::Outline,
            ..self
        }
    }

    /// The classes of the swatch: `key-mark`, the colour's and the shape's.
    pub fn mark_class(&self) -> String {
        format!("key-mark {} {}", self.color.class(), self.mark.class())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_swatch_has_the_class_of_its_colour_and_its_shape() {
        let first = KeyEntry::new("Done", KeyColor::Series(Slot::nth(0)));
        assert_eq!(first.mark_class(), "key-mark s-1 solid");
        assert_eq!(
            KeyEntry::new("Planned", KeyColor::Series(Slot::nth(1)))
                .dashed()
                .mark_class(),
            "key-mark s-2 dashed"
        );
        assert_eq!(
            KeyEntry::new("Over", KeyColor::Danger)
                .outline()
                .mark_class(),
            "key-mark key-danger outline"
        );
    }

    #[test]
    fn every_colour_and_shape_has_a_class_of_its_own() {
        let colours = [
            KeyColor::Series(Slot::NEUTRAL),
            KeyColor::Ok,
            KeyColor::Warn,
            KeyColor::Danger,
            KeyColor::Info,
        ];
        let classes: std::collections::BTreeSet<String> =
            colours.iter().map(|c| c.class()).collect();
        assert_eq!(classes.len(), colours.len());
        let marks = [KeyMark::Solid, KeyMark::Dashed, KeyMark::Outline];
        let classes: std::collections::BTreeSet<&str> = marks.iter().map(|m| m.class()).collect();
        assert_eq!(classes.len(), marks.len());
    }
}

//! What an avatar of the Leptos widget (`aba_ui::Avatar`) and of its maud twin
//! (`aba_kit::ui::Avatar`) share: the letters it shows for a name and its sizes.

/// The letters an avatar shows for `name`: the first letter or digit of the first and of the
/// last word ("Kai Muster" is "KM"), that of a single word, `?` for no name. A sign in front of a
/// word (a quote, a bracket) is skipped, and a word with no letter or digit ("&") counts for
/// nothing: "(Group) name" is "GN".
pub fn initials(name: &str) -> String {
    let mut words = name
        .split_whitespace()
        .filter_map(|w| w.chars().find(|c| c.is_alphanumeric()));
    let first = words.next();
    let last = words.next_back();
    let letters: String = first.into_iter().chain(last).collect();
    if letters.is_empty() {
        "?".to_string()
    } else {
        letters.to_uppercase()
    }
}

/// How large an avatar is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AvatarSize {
    /// 24 px: a face beside a line of a message list (0.9.0).
    XSmall,
    /// 28 px.
    Small,
    /// 36 px: the face in a list row (0.9.0).
    Compact,
    /// 40 px.
    #[default]
    Medium,
    /// 64 px.
    Large,
    /// 96 px: the head of a person's or a card's own page (0.5.0).
    XLarge,
    /// The width of its box, square (with rounded corners, not a circle): a tile's cover (0.5.0).
    Fill,
}

impl AvatarSize {
    /// The picture's width and height in px (and the size the stylesheet gives the initials).
    /// For [`AvatarSize::Fill`] the size its picture is asked in (the stylesheet makes it as
    /// wide as its box).
    pub const fn pixels(self) -> u32 {
        match self {
            AvatarSize::XSmall => 24,
            AvatarSize::Small => 28,
            AvatarSize::Compact => 36,
            AvatarSize::Medium => 40,
            AvatarSize::Large => 64,
            AvatarSize::XLarge => 96,
            AvatarSize::Fill => 256,
        }
    }

    /// The class beside `.avatar`; none for the medium size.
    pub const fn class(self) -> &'static str {
        match self {
            AvatarSize::XSmall => "avatar xsmall",
            AvatarSize::Small => "avatar small",
            AvatarSize::Compact => "avatar compact",
            AvatarSize::Medium => "avatar",
            AvatarSize::Large => "avatar large",
            AvatarSize::XLarge => "avatar xlarge",
            AvatarSize::Fill => "avatar fill",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_come_from_the_first_and_the_last_word() {
        assert_eq!(initials("Kai Muster"), "KM");
        assert_eq!(initials("kai de muster"), "KM");
        assert_eq!(initials("  Kai  "), "K");
        assert_eq!(initials("élan"), "É");
        assert_eq!(initials(""), "?");
        assert_eq!(initials("   "), "?");
        // a sign in front of a word is skipped; a word of signs only counts for nothing
        assert_eq!(initials("\"Quoted\" name"), "QN");
        assert_eq!(initials("(Group) name"), "GN");
        assert_eq!(initials("Kai & Muster"), "KM");
        assert_eq!(initials("7 Eleven"), "7E");
        assert_eq!(initials("((("), "?");
    }

    #[test]
    fn a_size_has_its_pixels_and_class() {
        assert_eq!(AvatarSize::default(), AvatarSize::Medium);
        assert_eq!(AvatarSize::XSmall.pixels(), 24);
        assert_eq!(AvatarSize::XSmall.class(), "avatar xsmall");
        assert_eq!(AvatarSize::Small.pixels(), 28);
        assert_eq!(AvatarSize::Compact.pixels(), 36);
        assert_eq!(AvatarSize::Compact.class(), "avatar compact");
        assert_eq!(AvatarSize::Medium.pixels(), 40);
        assert_eq!(AvatarSize::Medium.class(), "avatar");
        assert_eq!(AvatarSize::Large.class(), "avatar large");
        assert_eq!(AvatarSize::XLarge.pixels(), 96);
        assert_eq!(AvatarSize::XLarge.class(), "avatar xlarge");
        assert_eq!(AvatarSize::Fill.class(), "avatar fill");
    }
}

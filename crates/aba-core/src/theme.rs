//! Owner: W5 (themes). A theme is a named palette times a scheme:
//!
//! - [`Scheme`]: system, light or dark; written as `data-theme="light|dark"` on `<html>` (no
//!   attribute for system), as in 0.3, so a 0.3 app keeps working.
//! - [`Palette`]: the colours; written as `data-palette="<name>"` on `<html>`. Every palette has
//!   a light and a dark variant. `aba` (the green look of 0.3) is the default.
//!
//! The one preference every app reads and writes is the cookie [`COOKIE_NAME`] (W5 defines its
//! value, the domain rule and the reading of the 0.3 `localStorage` key; docs/themes.md).
//!
//! Foundation stub: the names below are what the gallery's top bar offers; W5 fills in the rest.

/// The light/dark scheme.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Scheme {
    /// Follow the system (`prefers-color-scheme`): no `data-theme` attribute.
    #[default]
    System,
    Light,
    Dark,
}

impl Scheme {
    pub const ALL: [Scheme; 3] = [Scheme::System, Scheme::Light, Scheme::Dark];

    /// The word in the cookie and in the gallery's `?scheme=`: `system`, `light`, `dark`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Scheme::System => "system",
            Scheme::Light => "light",
            Scheme::Dark => "dark",
        }
    }

    /// The word back; anything else is `None`.
    pub fn parse(text: &str) -> Option<Scheme> {
        Scheme::ALL.into_iter().find(|s| s.as_str() == text)
    }

    /// The value of `data-theme` on `<html>`; `None` means no attribute.
    pub const fn attribute(self) -> Option<&'static str> {
        match self {
            Scheme::System => None,
            Scheme::Light => Some("light"),
            Scheme::Dark => Some("dark"),
        }
    }
}

/// A named palette.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Palette {
    /// The green look of 0.3: the default.
    #[default]
    Aba,
    /// Orange accent on deep blue (dark), a warm light variant.
    Ember,
    /// Blue.
    Ocean,
    /// Violet.
    Plum,
    /// High contrast, for accessibility.
    Contrast,
}

impl Palette {
    pub const ALL: [Palette; 5] = [
        Palette::Aba,
        Palette::Ember,
        Palette::Ocean,
        Palette::Plum,
        Palette::Contrast,
    ];

    /// The value of `data-palette` and the word in the cookie.
    pub const fn name(self) -> &'static str {
        match self {
            Palette::Aba => "aba",
            Palette::Ember => "ember",
            Palette::Ocean => "ocean",
            Palette::Plum => "plum",
            Palette::Contrast => "contrast",
        }
    }

    /// The name back; anything else is `None`.
    pub fn parse(text: &str) -> Option<Palette> {
        Palette::ALL.into_iter().find(|p| p.name() == text)
    }
}

/// The cookie that holds the person's theme for every app (W5 defines the value).
pub const COOKIE_NAME: &str = "aba_theme";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for scheme in Scheme::ALL {
            assert_eq!(Scheme::parse(scheme.as_str()), Some(scheme));
        }
        for palette in Palette::ALL {
            assert_eq!(Palette::parse(palette.name()), Some(palette));
        }
        assert_eq!(Palette::default(), Palette::Aba);
        assert_eq!(Scheme::System.attribute(), None);
        assert_eq!(Scheme::parse("Dark"), None);
    }
}

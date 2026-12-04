//! Owner: W5 (themes). The WCAG 2 contrast ratio of two colours, for the test that checks every
//! palette times scheme (body and muted text on the background and the surfaces at least 4.5:1,
//! text on a primary button at least 4.5:1, focus ring and control borders at least 3:1).

/// An sRGB colour, 8 bits per channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    /// `#rrggbb` (or `#rgb`); `None` for anything else.
    pub fn parse_hex(text: &str) -> Option<Rgb> {
        let hex = text.trim().strip_prefix('#')?;
        let channel = |s: &str| u8::from_str_radix(s, 16).ok();
        match hex.len() {
            6 => Some(Rgb(
                channel(&hex[0..2])?,
                channel(&hex[2..4])?,
                channel(&hex[4..6])?,
            )),
            3 => {
                let one = |i: usize| channel(&hex[i..=i]).map(|v| v * 17);
                Some(Rgb(one(0)?, one(1)?, one(2)?))
            }
            _ => None,
        }
    }

    /// The relative luminance (WCAG 2), 0 for black to 1 for white.
    pub fn luminance(self) -> f64 {
        let linear = |c: u8| {
            let c = f64::from(c) / 255.0;
            if c <= 0.039_28 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(self.0) + 0.7152 * linear(self.1) + 0.0722 * linear(self.2)
    }
}

/// The contrast ratio of two colours, 1 to 21, whichever is lighter.
pub fn ratio(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (a.luminance(), b.luminance());
    let (light, dark) = if la >= lb { (la, lb) } else { (lb, la) };
    (light + 0.05) / (dark + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn black_on_white_is_21() {
        let (black, white) = (Rgb(0, 0, 0), Rgb(255, 255, 255));
        assert!((ratio(black, white) - 21.0).abs() < 1e-9);
        assert!((ratio(white, white) - 1.0).abs() < 1e-9);
        assert_eq!(Rgb::parse_hex("#2f6b3a"), Some(Rgb(0x2f, 0x6b, 0x3a)));
        assert_eq!(Rgb::parse_hex("#fff"), Some(Rgb(255, 255, 255)));
        assert_eq!(Rgb::parse_hex("2f6b3a"), None);
        // The 0.3 light text on its background.
        let text = Rgb::parse_hex("#1c1f1b").unwrap();
        let bg = Rgb::parse_hex("#f6f5f0").unwrap();
        assert!(ratio(text, bg) > 4.5);
    }
}

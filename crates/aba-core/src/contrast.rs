//! The WCAG 2 contrast ratio of two colours, for the test that checks every
//! palette times scheme (body and muted text on the background and the surfaces at least 4.5:1,
//! text on a primary button at least 4.5:1, focus ring and control borders at least 3:1), and for the
//! gates of the chart colours (0.6.0): [`delta_e`] and [`delta_e_cvd`] (OKLab distance, also as a
//! person with protan, deutan or tritan vision sees it), and the test that holds every palette
//! times scheme to them (docs/charts.md section 3).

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

    /// `#rrggbb` in lower case: the one form an `input type=color` takes as its value (0.9.0).
    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }

    /// `rgb(r, g, b)`: how a browser's `getComputedStyle` writes an opaque colour (the browser
    /// tests compare with it).
    pub fn css_rgb(self) -> String {
        format!("rgb({}, {}, {})", self.0, self.1, self.2)
    }

    /// `rgb(r, g, b)` or `rgba(r, g, b, a)` as `getComputedStyle` writes it (the alpha is
    /// dropped); `None` for anything else.
    pub fn parse_css_rgb(text: &str) -> Option<Rgb> {
        let text = text.trim();
        let inner = text
            .strip_prefix("rgba(")
            .or_else(|| text.strip_prefix("rgb("))?
            .strip_suffix(')')?;
        let mut parts = inner.split(',').map(str::trim);
        let mut channel = || parts.next()?.parse::<u8>().ok();
        Some(Rgb(channel()?, channel()?, channel()?))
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

/// A colour as an `input type=color` takes it: `#rrggbb` in lower case, from `#rrggbb` or `#rgb` in
/// any case; `None` for anything else (0.9.0).
pub fn hex_colour(text: &str) -> Option<String> {
    Rgb::parse_hex(text).map(Rgb::hex)
}

/// The contrast ratio of two colours, 1 to 21, whichever is lighter.
pub fn ratio(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (a.luminance(), b.luminance());
    let (light, dark) = if la >= lb { (la, lb) } else { (lb, la) };
    (light + 0.05) / (dark + 0.05)
}

/// A kind of colour vision deficiency a colour is simulated for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cvd {
    /// No red cones.
    Protan,
    /// No green cones.
    Deutan,
    /// No blue cones.
    Tritan,
}

impl Cvd {
    /// The three kinds.
    pub const ALL: [Cvd; 3] = [Cvd::Protan, Cvd::Deutan, Cvd::Tritan];

    /// Machado, Oliveira and Fernandes (2009), severity 1.0, on linear RGB.
    const fn matrix(self) -> [[f64; 3]; 3] {
        match self {
            Cvd::Protan => [
                [0.152_286, 1.052_583, -0.204_868],
                [0.114_503, 0.786_281, 0.099_216],
                [-0.003_882, -0.048_116, 1.051_998],
            ],
            Cvd::Deutan => [
                [0.367_322, 0.860_646, -0.227_968],
                [0.280_085, 0.672_501, 0.047_413],
                [-0.011_820, 0.042_940, 0.968_881],
            ],
            Cvd::Tritan => [
                [1.255_528, -0.076_749, -0.178_779],
                [-0.078_411, 0.930_809, 0.147_602],
                [0.004_733, 0.691_367, 0.303_900],
            ],
        }
    }
}

impl Rgb {
    /// The linear (not gamma encoded) channels, 0 to 1.
    fn linear(self) -> [f64; 3] {
        let one = |c: u8| {
            let c = f64::from(c) / 255.0;
            if c <= 0.040_45 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        [one(self.0), one(self.1), one(self.2)]
    }
}

/// The colour in OKLab (`[L, a, b]`), from linear RGB.
fn oklab_of_linear([r, g, b]: [f64; 3]) -> [f64; 3] {
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    [
        0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s,
    ]
}

/// The colour as a person with the deficiency sees it, in linear RGB.
fn simulated(c: Rgb, kind: Cvd) -> [f64; 3] {
    let [r, g, b] = c.linear();
    let m = kind.matrix();
    let row = |i: usize| (m[i][0] * r + m[i][1] * g + m[i][2] * b).clamp(0.0, 1.0);
    [row(0), row(1), row(2)]
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    100.0 * ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// How different two colours look to a person with full colour vision: the distance in OKLab,
/// times 100. 0 for the same colour; about 15 is the least that tells two neighbours apart.
pub fn delta_e(a: Rgb, b: Rgb) -> f64 {
    distance(oklab_of_linear(a.linear()), oklab_of_linear(b.linear()))
}

/// [`delta_e`] after both colours are simulated for `kind`.
pub fn delta_e_cvd(a: Rgb, b: Rgb, kind: Cvd) -> f64 {
    distance(
        oklab_of_linear(simulated(a, kind)),
        oklab_of_linear(simulated(b, kind)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Palette;
    use crate::tokens::{DataColours, Tokens, tokens};

    fn rgb(hex: &str) -> Rgb {
        Rgb::parse_hex(hex).unwrap_or_else(|| panic!("{hex}"))
    }

    #[test]
    fn a_colour_is_written_the_way_a_colour_input_takes_it() {
        assert_eq!(hex_colour("#2F6B3A").as_deref(), Some("#2f6b3a"));
        assert_eq!(hex_colour(" #abc ").as_deref(), Some("#aabbcc"));
        assert_eq!(hex_colour("2f6b3a"), None);
        assert_eq!(hex_colour("#12345"), None);
        assert_eq!(hex_colour("red"), None);
        assert_eq!(Rgb(0, 15, 255).hex(), "#000fff");
    }

    /// Every way `data` fails the gates in `set` (one line each); empty when it passes. The
    /// gates (docs/charts.md section 3): neighbouring series at least 15 apart for normal
    /// vision and at least 8 for a protan, deutan and tritan eye; every series, also the
    /// neutral one, at least 3:1 (4.5:1 in the `contrast` palette) on the page and both
    /// surfaces; the page's text at least 4.5:1 (7:1 in `contrast`) on every ramp step; the
    /// ramps in order, each step visibly apart from the next.
    fn data_failures(name: &str, set: &Tokens, contrast: bool, dark: bool) -> Vec<String> {
        let data: &DataColours = set.data;
        let mut out = Vec::new();
        let surfaces = [rgb(set.bg), rgb(set.surface), rgb(set.surface_2)];
        let mark = if contrast { 4.5 } else { 3.0 };
        for (i, hex) in data.series.iter().enumerate() {
            for (s, surface) in surfaces.iter().enumerate() {
                let r = ratio(rgb(hex), *surface);
                if r < mark {
                    out.push(format!(
                        "{name}: series-{i} {hex} on surface {s} = {r:.2} < {mark}"
                    ));
                }
            }
        }
        for i in 1..8 {
            let (a, b) = (rgb(data.series[i]), rgb(data.series[i + 1]));
            let normal = delta_e(a, b);
            if normal < 15.0 {
                out.push(format!(
                    "{name}: series-{i} and {} differ {normal:.1} < 15",
                    i + 1
                ));
            }
            for kind in Cvd::ALL {
                let d = delta_e_cvd(a, b, kind);
                if d < 8.0 {
                    out.push(format!(
                        "{name}: series-{i} and {} differ {d:.1} < 8 for {kind:?}",
                        i + 1
                    ));
                }
            }
        }
        let need = if contrast { 7.0 } else { 4.5 };
        let text = rgb(set.text);
        for (what, steps) in [("seq", &data.seq[..]), ("div", &data.div[..])] {
            for (i, hex) in steps.iter().enumerate() {
                let r = ratio(text, rgb(hex));
                if r < need {
                    out.push(format!(
                        "{name}: {what}-{i} {hex} under text = {r:.2} < {need}"
                    ));
                }
            }
        }
        // The sequential ramp runs from the page's end of the lightness scale into the other
        // (lighter to darker in light, darker to lighter in dark); the diverging one is
        // mirrored around its middle; neighbours differ by at least 4.5.
        let lum = |hex: &str| rgb(hex).luminance();
        for w in data.seq.windows(2) {
            let ordered = if dark {
                lum(w[1]) > lum(w[0])
            } else {
                lum(w[1]) < lum(w[0])
            };
            if !ordered || delta_e(rgb(w[0]), rgb(w[1])) < 4.5 {
                out.push(format!("{name}: seq {} and {} are not a ramp", w[0], w[1]));
            }
        }
        for w in data.div.windows(2) {
            if delta_e(rgb(w[0]), rgb(w[1])) < 4.5 {
                out.push(format!("{name}: div {} and {} are too close", w[0], w[1]));
            }
        }
        for side in 0..3 {
            let (outer, inner) = (lum(data.div[side]), lum(data.div[side + 1]));
            let ordered = if dark { outer > inner } else { outer < inner };
            let (outer, inner) = (lum(data.div[6 - side]), lum(data.div[5 - side]));
            let mirrored = if dark { outer > inner } else { outer < inner };
            if !ordered || !mirrored {
                out.push(format!(
                    "{name}: div step {side} is not further from the middle"
                ));
            }
        }
        out
    }

    #[test]
    fn every_palette_passes_the_data_colour_gates() {
        let mut failures = Vec::new();
        for palette in Palette::ALL {
            for dark in [false, true] {
                let name = format!("{} {}", palette.name(), if dark { "dark" } else { "light" });
                failures.extend(data_failures(
                    &name,
                    tokens(palette, dark),
                    palette == Palette::Contrast,
                    dark,
                ));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn the_series_keep_their_colour_in_four_palettes() {
        for dark in [false, true] {
            let reference = tokens(Palette::Aba, dark).data;
            for palette in [Palette::Ember, Palette::Ocean, Palette::Plum] {
                assert_eq!(tokens(palette, dark).data, reference, "{}", palette.name());
            }
            assert_ne!(tokens(Palette::Contrast, dark).data.series[1], "");
        }
        // The contrast palette's light series are deeper than the others'.
        assert_ne!(
            tokens(Palette::Contrast, false).data.series,
            tokens(Palette::Aba, false).data.series
        );
    }

    #[test]
    fn the_gates_see_a_failure() {
        // The reference palette as it was: its light slots 2 to 5 are below 3:1 on the
        // surfaces, and its yellow and pink are 5.6 apart for a tritan eye.
        let reference = DataColours {
            series: [
                "#767676", "#257de0", "#f47230", "#00b894", "#f2a600", "#ee7fac", "#008a17",
                "#6a4ce2", "#ec4647",
            ],
            ..*tokens(Palette::Aba, false).data
        };
        let data: &'static DataColours = Box::leak(Box::new(reference));
        let set = Tokens {
            data,
            ..*tokens(Palette::Aba, false)
        };
        let failures = data_failures("reference", &set, false, false);
        assert!(
            failures.iter().any(|f| f.contains("on surface")),
            "{failures:#?}"
        );
        assert!(
            failures.iter().any(|f| f.contains("for Tritan")),
            "{failures:#?}"
        );
    }

    #[test]
    fn colour_difference_is_zero_for_a_colour_and_symmetric() {
        let (blue, orange) = (rgb("#257de0"), rgb("#f47230"));
        assert!(delta_e(blue, blue).abs() < 1e-9);
        assert!((delta_e(blue, orange) - delta_e(orange, blue)).abs() < 1e-9);
        assert!(delta_e(blue, orange) > 30.0);
        // Black and white: OKLab lightness 0 and 1, so 100.
        assert!((delta_e(rgb("#000000"), rgb("#ffffff")) - 100.0).abs() < 0.01);
        // A tritan eye sees blue against yellow worse than a normal eye does.
        let yellow = rgb("#f2c500");
        assert!(delta_e_cvd(blue, yellow, Cvd::Tritan) < delta_e(blue, yellow));
    }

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

    #[test]
    fn the_browsers_form_round_trips() {
        let green = Rgb::parse_hex("#2f6b3a").unwrap();
        assert_eq!(green.css_rgb(), "rgb(47, 107, 58)");
        assert_eq!(Rgb::parse_css_rgb("rgb(47, 107, 58)"), Some(green));
        assert_eq!(Rgb::parse_css_rgb("rgba(47, 107, 58, 0.5)"), Some(green));
        assert_eq!(Rgb::parse_css_rgb("#2f6b3a"), None);
        assert_eq!(Rgb::parse_css_rgb("rgb(300, 0, 0)"), None);
    }
}

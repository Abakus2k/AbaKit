//! Owner: W5 (themes). The one source of the token values: a table of every palette times both
//! variants (light, dark), from which `assets/theme/00-tokens.css` is generated
//! (`cargo xtask css`, [`generated_css`]) and committed; `crates/xtask/tests/committed.rs` fails
//! when the committed file differs from the generator's output. A test checks the contrast of
//! every palette times variant ([`CHECKS`], at least 4.5:1 for text and 3:1 for the focus ring
//! and the borders of controls; the `contrast` palette at least 7:1 and 4.5:1).
//!
//! A new token: a field in [`Tokens`], its value in every set, its name in [`Tokens::entries`],
//! then `cargo xtask css`. A new palette: a [`Palette`] variant, its two sets in [`tokens`], its
//! texts (`texts/themes.rs`) and its name in `assets/aba-boot.js`.

use crate::theme::{Look, Palette, Scheme};

/// The custom properties of one palette in one variant (light or dark). Every value is a
/// `#rrggbb` colour apart from `shadow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tokens {
    /// The page.
    pub bg: &'static str,
    /// Cards, sheets, fields, the navigation.
    pub surface: &'static str,
    /// A second surface: hover, a switch's track, a badge.
    pub surface_2: &'static str,
    /// Body text (and the background of a toast, with `bg` as its text).
    pub text: &'static str,
    /// Secondary text: hints, labels of the navigation, meta lines.
    pub muted: &'static str,
    /// Dividers and the edges of cards: decoration, no contrast rule.
    pub border: &'static str,
    /// The edge of a control (field, select, switch track, swatch): at least 3:1.
    pub control_border: &'static str,
    /// The accent: links, primary buttons, the checked switch, the current tab.
    pub primary: &'static str,
    /// The accent where it is text on a light accent (pressed, current) or a hover.
    pub primary_strong: &'static str,
    /// Text on `primary`.
    pub on_primary: &'static str,
    /// A light accent background: pressed, current.
    pub primary_soft: &'static str,
    /// The focus ring.
    pub focus: &'static str,
    /// Errors and destructive actions.
    pub danger: &'static str,
    /// Text on `danger`.
    pub on_danger: &'static str,
    /// The background of an error box.
    pub danger_soft: &'static str,
    /// The background of a warning (`.note`).
    pub warn_bg: &'static str,
    /// Text on `warn_bg`.
    pub warn_text: &'static str,
    /// The shadow of cards, toasts and sheets.
    pub shadow: &'static str,
}

/// The custom property of each field.
const NAMES: [&str; 18] = [
    "--bg",
    "--surface",
    "--surface-2",
    "--text",
    "--muted",
    "--border",
    "--control-border",
    "--primary",
    "--primary-strong",
    "--on-primary",
    "--primary-soft",
    "--focus",
    "--danger",
    "--on-danger",
    "--danger-soft",
    "--warn-bg",
    "--warn-text",
    "--shadow",
];

impl Tokens {
    /// Every token as `(custom property, value)`, in the order of the stylesheet.
    pub const fn entries(&self) -> [(&'static str, &'static str); 18] {
        let values = [
            self.bg,
            self.surface,
            self.surface_2,
            self.text,
            self.muted,
            self.border,
            self.control_border,
            self.primary,
            self.primary_strong,
            self.on_primary,
            self.primary_soft,
            self.focus,
            self.danger,
            self.on_danger,
            self.danger_soft,
            self.warn_bg,
            self.warn_text,
            self.shadow,
        ];
        let mut out = [("", ""); 18];
        let mut i = 0;
        while i < 18 {
            out[i] = (NAMES[i], values[i]);
            i += 1;
        }
        out
    }

    /// The value of the custom property `name` (`--primary`), if it is one of these.
    pub fn get(&self, name: &str) -> Option<&'static str> {
        self.entries()
            .into_iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v)
    }
}

const SHADOW_LIGHT: &str = "0 1px 2px rgb(0 0 0 / 0.05), 0 4px 18px rgb(0 0 0 / 0.05)";
const SHADOW_DARK: &str = "0 1px 2px rgb(0 0 0 / 0.4)";

/// aba, light: the green look of 0.3 (its values, plus `control_border`).
pub const ABA_LIGHT: Tokens = Tokens {
    bg: "#f6f5f0",
    surface: "#ffffff",
    surface_2: "#eeede6",
    text: "#1c1f1b",
    muted: "#565d53",
    border: "#d6d4c9",
    control_border: "#878c82",
    primary: "#2f6b3a",
    primary_strong: "#22502b",
    on_primary: "#ffffff",
    primary_soft: "#e2eedf",
    focus: "#1a5fb4",
    danger: "#b3261e",
    on_danger: "#ffffff",
    danger_soft: "#fbe8e5",
    warn_bg: "#fcefdc",
    warn_text: "#6e3510",
    shadow: SHADOW_LIGHT,
};

/// aba, dark: the green look of 0.3.
pub const ABA_DARK: Tokens = Tokens {
    bg: "#141713",
    surface: "#1d211c",
    surface_2: "#272c26",
    text: "#e8ebe4",
    muted: "#a8b0a1",
    border: "#384036",
    control_border: "#6f7869",
    primary: "#8fcf98",
    primary_strong: "#b2e2b8",
    on_primary: "#0e1a10",
    primary_soft: "#233629",
    focus: "#8ab4ff",
    danger: "#ff8a7f",
    on_danger: "#2a0805",
    danger_soft: "#3a1d1a",
    warn_bg: "#3a2a16",
    warn_text: "#f5cf9f",
    shadow: SHADOW_DARK,
};

/// ember, light: burnt orange on warm paper.
pub const EMBER_LIGHT: Tokens = Tokens {
    bg: "#fbf7f2",
    surface: "#ffffff",
    surface_2: "#f3ebe2",
    text: "#1f1a16",
    muted: "#62574e",
    border: "#e4d8cc",
    control_border: "#928579",
    primary: "#b4441a",
    primary_strong: "#8c3210",
    on_primary: "#ffffff",
    primary_soft: "#fbe3d6",
    focus: "#1d5fbf",
    danger: "#b42318",
    on_danger: "#ffffff",
    danger_soft: "#fde8e6",
    warn_bg: "#fdf0d5",
    warn_text: "#6b3a0c",
    shadow: SHADOW_LIGHT,
};

/// ember, dark: orange on deep blue (the feel of the workout app's own tokens).
pub const EMBER_DARK: Tokens = Tokens {
    bg: "#0b0f14",
    surface: "#141a22",
    surface_2: "#1b232d",
    text: "#e8edf2",
    muted: "#94a1b0",
    border: "#2a3441",
    control_border: "#5b6a7c",
    primary: "#ff7a45",
    primary_strong: "#ff9366",
    on_primary: "#1a0b04",
    primary_soft: "#3a2219",
    focus: "#7fb2ff",
    danger: "#f87171",
    on_danger: "#1f0606",
    danger_soft: "#3a1a1d",
    warn_bg: "#3a2c10",
    warn_text: "#fbd58a",
    shadow: SHADOW_DARK,
};

/// ocean, light: blue.
pub const OCEAN_LIGHT: Tokens = Tokens {
    bg: "#f3f7fb",
    surface: "#ffffff",
    surface_2: "#e6eef6",
    text: "#111c27",
    muted: "#4f5e6d",
    border: "#d0dce8",
    control_border: "#7d8c9b",
    primary: "#1d5fa8",
    primary_strong: "#144a85",
    on_primary: "#ffffff",
    primary_soft: "#dce9f8",
    focus: "#7a3fc4",
    danger: "#b3261e",
    on_danger: "#ffffff",
    danger_soft: "#fbe8e5",
    warn_bg: "#fcefdc",
    warn_text: "#6e3510",
    shadow: SHADOW_LIGHT,
};

/// ocean, dark: blue.
pub const OCEAN_DARK: Tokens = Tokens {
    bg: "#0d1520",
    surface: "#142030",
    surface_2: "#1c2a3d",
    text: "#e6eef7",
    muted: "#9fb0c2",
    border: "#2a3a50",
    control_border: "#5d7189",
    primary: "#7cb8f5",
    primary_strong: "#a6cff8",
    on_primary: "#061423",
    primary_soft: "#1a3250",
    focus: "#d7a6ff",
    danger: "#ff8a7f",
    on_danger: "#2a0805",
    danger_soft: "#3a1d22",
    warn_bg: "#33290f",
    warn_text: "#f5cf9f",
    shadow: SHADOW_DARK,
};

/// plum, light: violet.
pub const PLUM_LIGHT: Tokens = Tokens {
    bg: "#f8f5fa",
    surface: "#ffffff",
    surface_2: "#efe8f4",
    text: "#1e1624",
    muted: "#5e5168",
    border: "#ddd2e4",
    control_border: "#8c7f96",
    primary: "#6b3fa0",
    primary_strong: "#52307c",
    on_primary: "#ffffff",
    primary_soft: "#ece0f7",
    focus: "#1a5fb4",
    danger: "#b3261e",
    on_danger: "#ffffff",
    danger_soft: "#fbe8e5",
    warn_bg: "#fcefdc",
    warn_text: "#6e3510",
    shadow: SHADOW_LIGHT,
};

/// plum, dark: violet.
pub const PLUM_DARK: Tokens = Tokens {
    bg: "#151019",
    surface: "#1e1724",
    surface_2: "#281f30",
    text: "#efe7f4",
    muted: "#b2a3be",
    border: "#3b2f46",
    control_border: "#76658a",
    primary: "#c9a2f2",
    primary_strong: "#dcc2f7",
    on_primary: "#1d0d2e",
    primary_soft: "#36264a",
    focus: "#8ab4ff",
    danger: "#ff8a7f",
    on_danger: "#2a0805",
    danger_soft: "#3a1b22",
    warn_bg: "#382a14",
    warn_text: "#f5cf9f",
    shadow: SHADOW_DARK,
};

/// contrast, light: black on white, a dark blue accent.
pub const CONTRAST_LIGHT: Tokens = Tokens {
    bg: "#ffffff",
    surface: "#ffffff",
    surface_2: "#f0f0f0",
    text: "#000000",
    muted: "#333333",
    border: "#000000",
    control_border: "#000000",
    primary: "#00419e",
    primary_strong: "#002b6b",
    on_primary: "#ffffff",
    primary_soft: "#d9e6ff",
    focus: "#b0006a",
    danger: "#9e0000",
    on_danger: "#ffffff",
    danger_soft: "#ffe5e5",
    warn_bg: "#fff1c2",
    warn_text: "#3d2600",
    shadow: "none",
};

/// contrast, dark: white on black, a yellow accent.
pub const CONTRAST_DARK: Tokens = Tokens {
    bg: "#000000",
    surface: "#000000",
    surface_2: "#1a1a1a",
    text: "#ffffff",
    muted: "#e6e6e6",
    border: "#ffffff",
    control_border: "#ffffff",
    primary: "#ffd60a",
    primary_strong: "#ffe866",
    on_primary: "#000000",
    primary_soft: "#332b00",
    focus: "#00e0ff",
    danger: "#ff8080",
    on_danger: "#000000",
    danger_soft: "#3d0000",
    warn_bg: "#332600",
    warn_text: "#ffe08a",
    shadow: "none",
};

/// The tokens of `palette`, dark or light.
pub const fn tokens(palette: Palette, dark: bool) -> &'static Tokens {
    match (palette, dark) {
        (Palette::Aba, false) => &ABA_LIGHT,
        (Palette::Aba, true) => &ABA_DARK,
        (Palette::Ember, false) => &EMBER_LIGHT,
        (Palette::Ember, true) => &EMBER_DARK,
        (Palette::Ocean, false) => &OCEAN_LIGHT,
        (Palette::Ocean, true) => &OCEAN_DARK,
        (Palette::Plum, false) => &PLUM_LIGHT,
        (Palette::Plum, true) => &PLUM_DARK,
        (Palette::Contrast, false) => &CONTRAST_LIGHT,
        (Palette::Contrast, true) => &CONTRAST_DARK,
    }
}

/// The browser bar's colour (`<meta name="theme-color">`) of `palette`: the accent in light,
/// the page in dark (the 0.3 choice).
pub const fn theme_color(palette: Palette, dark: bool) -> &'static str {
    let set = tokens(palette, dark);
    if dark { set.bg } else { set.primary }
}

/// The `theme-color` metas of a look: `(content, media)`. One without a media query for a
/// picked scheme; for the system's scheme one per `prefers-color-scheme`.
pub fn theme_color_metas(look: Look) -> Vec<(&'static str, Option<&'static str>)> {
    match look.scheme {
        Scheme::Light => vec![(theme_color(look.palette, false), None)],
        Scheme::Dark => vec![(theme_color(look.palette, true), None)],
        Scheme::System => vec![
            (
                theme_color(look.palette, false),
                Some("(prefers-color-scheme: light)"),
            ),
            (
                theme_color(look.palette, true),
                Some("(prefers-color-scheme: dark)"),
            ),
        ],
    }
}

/// What a check compares: a foreground token on a background token, and the least ratio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Check {
    pub fg: &'static str,
    pub bg: &'static str,
    pub min: f64,
    /// Where the pair appears.
    pub why: &'static str,
}

const fn check(fg: &'static str, bg: &'static str, min: f64, why: &'static str) -> Check {
    Check { fg, bg, min, why }
}

/// The contrast every palette times variant must reach (WCAG 2.2 1.4.3 for text, 1.4.11 for the
/// focus ring and the edges of controls). The `contrast` palette must reach 7:1 where this says
/// 4.5 and 4.5:1 where it says 3 ([`required`]).
pub const CHECKS: &[Check] = &[
    check("--text", "--bg", 4.5, "body text"),
    check("--text", "--surface", 4.5, "text on a card"),
    check("--text", "--surface-2", 4.5, "text on a hover or a badge"),
    check("--muted", "--bg", 4.5, "muted text"),
    check("--muted", "--surface", 4.5, "muted text on a card"),
    check("--muted", "--surface-2", 4.5, "muted text on a hover"),
    check("--primary", "--bg", 4.5, "a link"),
    check(
        "--primary",
        "--surface",
        4.5,
        "a link or a ghost button on a card",
    ),
    check("--primary-strong", "--surface", 4.5, "the current tab"),
    check(
        "--primary-strong",
        "--primary-soft",
        4.5,
        "a pressed button",
    ),
    check("--text", "--primary-soft", 4.5, "text on a light accent"),
    check("--on-primary", "--primary", 4.5, "a primary button"),
    check(
        "--on-primary",
        "--primary-strong",
        4.5,
        "a primary button, hovered",
    ),
    check("--danger", "--bg", 4.5, "an error line"),
    check("--danger", "--surface", 4.5, "an error line on a card"),
    check(
        "--on-danger",
        "--danger",
        4.5,
        "a danger button, an error toast",
    ),
    check("--text", "--danger-soft", 4.5, "the error box"),
    check(
        "--danger",
        "--danger-soft",
        4.5,
        "a danger badge's text, the error box's icon",
    ),
    check(
        "--danger",
        "--surface-2",
        4.5,
        "a danger-text button, hovered",
    ),
    check("--warn-text", "--warn-bg", 4.5, "a warning note"),
    check("--focus", "--bg", 3.0, "the focus ring"),
    check("--focus", "--surface", 3.0, "the focus ring on a card"),
    check("--control-border", "--bg", 3.0, "the edge of a control"),
    check(
        "--control-border",
        "--surface",
        3.0,
        "the edge of a control on a card",
    ),
];

/// The least ratio of `check` in `palette`: higher for the `contrast` palette.
pub fn required(check: &Check, palette: Palette) -> f64 {
    match palette {
        Palette::Contrast if check.min >= 4.5 => 7.0,
        Palette::Contrast => 4.5,
        _ => check.min,
    }
}

/// Every check that fails, as one line each (`ember dark: --muted on --surface-2 = 4.21 < 4.5
/// (muted text on a hover)`); empty when the table passes.
pub fn contrast_failures() -> Vec<String> {
    let mut out = Vec::new();
    for palette in Palette::ALL {
        for dark in [false, true] {
            let set = tokens(palette, dark);
            for check in CHECKS {
                let need = required(check, palette);
                let colour = |name: &str| {
                    set.get(name)
                        .and_then(crate::contrast::Rgb::parse_hex)
                        .unwrap_or_else(|| panic!("{name} is no #rrggbb colour"))
                };
                let ratio = crate::contrast::ratio(colour(check.fg), colour(check.bg));
                if ratio < need {
                    out.push(format!(
                        "{} {}: {} on {} = {ratio:.2} < {need} ({})",
                        palette.name(),
                        if dark { "dark" } else { "light" },
                        check.fg,
                        check.bg,
                        check.why
                    ));
                }
            }
        }
    }
    out
}

/// The comment at the top of the generated file (it starts with the owner, as every partial).
const HEADER: &str = "\
/* Owner: W5 (themes). The design tokens of every palette in light and dark. GENERATED by
   cargo xtask css from the token table in crates/aba-core/src/tokens.rs: change the table, never
   this file (crates/xtask/tests/committed.rs compares them). docs/themes.md explains the rules.

   Where the values apply: <html> carries data-palette=\"<name>\" (aba when it has none) and
   data-theme=\"light\" or \"dark\" (none: prefers-color-scheme decides). Any element may carry
   them too: an element with both shows that palette and scheme (the theme gallery), one with
   data-palette alone shows that palette in the scheme of the nearest data-theme above it, or
   the system's (a swatch). Every palette's light set comes first, then its dark set for the
   system's dark, then its dark set for data-theme=\"dark\"; a picked scheme wins over the
   system's by specificity, a later palette over the default by order. */
";

/// The selector of the elements whose palette is `palette`: `:root` stands for aba as well, so
/// a page without `data-palette` (and every 0.3 app) shows aba.
fn palette_selectors(palette: Palette) -> Vec<String> {
    let own = format!("[data-palette=\"{}\"]", palette.name());
    match palette {
        Palette::Aba => vec![":root".to_string(), own],
        _ => vec![own],
    }
}

/// The selectors of the elements whose palette is `palette` and whose picked scheme is
/// `scheme` (`light` or `dark`): on the element itself, or on an ancestor when the element
/// picks none.
fn picked_selectors(palette: Palette, scheme: &str) -> Vec<String> {
    let theme = format!("[data-theme=\"{scheme}\"]");
    let own = format!("[data-palette=\"{}\"]", palette.name());
    let mut out = Vec::new();
    if palette == Palette::Aba {
        out.push(format!(":root{theme}"));
    }
    out.push(format!("{theme}{own}"));
    out.push(format!("{theme} {own}:not([data-theme])"));
    out
}

/// One rule: the selectors one per line, then the tokens, indented by `indent`.
fn rule(out: &mut String, indent: &str, selectors: &[String], set: &Tokens) {
    let list: Vec<String> = selectors.iter().map(|s| format!("{indent}{s}")).collect();
    out.push_str(&list.join(",\n"));
    out.push_str(" {\n");
    for (name, value) in set.entries() {
        out.push_str(&format!("{indent}  {name}: {value};\n"));
    }
    out.push_str(&format!("{indent}}}\n"));
}

/// The token CSS (`assets/theme/00-tokens.css`) generated from the table. `cargo xtask css`
/// writes it.
pub fn generated_css() -> Option<String> {
    let mut out = String::from(HEADER);
    out.push_str(
        "\n/* The same in every palette, and the scheme of the browser's own controls. */\n\n\
         :root {\n  --radius: 14px;\n  --nav-h: 64px;\n  --safe-b: env(safe-area-inset-bottom, 0px);\n  \
         color-scheme: light dark;\n}\n\n\
         [data-theme=\"light\"] {\n  color-scheme: light;\n}\n\n\
         [data-theme=\"dark\"] {\n  color-scheme: dark;\n}\n",
    );
    for palette in Palette::ALL {
        let name = palette.name();
        let light = tokens(palette, false);
        let dark = tokens(palette, true);
        let mut selectors = palette_selectors(palette);
        selectors.extend(picked_selectors(palette, "light"));
        out.push_str(&format!("\n/* {name}: light */\n\n"));
        rule(&mut out, "", &selectors, light);
        out.push_str(&format!(
            "\n/* {name}: dark, as the system prefers */\n\n@media (prefers-color-scheme: dark) {{\n"
        ));
        rule(&mut out, "  ", &palette_selectors(palette), dark);
        out.push_str("}\n");
        out.push_str(&format!("\n/* {name}: dark, picked */\n\n"));
        rule(&mut out, "", &picked_selectors(palette, "dark"), dark);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::Rgb;

    #[test]
    fn every_palette_passes_the_contrast_checks() {
        let failures = contrast_failures();
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn the_checks_see_a_failure() {
        // The checker itself: a muted text as light as the page fails.
        let set = Tokens {
            muted: ABA_LIGHT.bg,
            ..ABA_LIGHT
        };
        let check = CHECKS.iter().find(|c| c.fg == "--muted").unwrap();
        let ratio = crate::contrast::ratio(
            Rgb::parse_hex(set.get(check.fg).unwrap()).unwrap(),
            Rgb::parse_hex(set.get(check.bg).unwrap()).unwrap(),
        );
        assert!(ratio < check.min);
        assert_eq!(required(check, Palette::Contrast), 7.0);
        let focus = CHECKS.iter().find(|c| c.fg == "--focus").unwrap();
        assert_eq!(required(focus, Palette::Contrast), 4.5);
        assert_eq!(required(check, Palette::Ember), 4.5);
    }

    #[test]
    fn every_colour_is_a_hex_colour_and_every_set_differs() {
        let mut seen = Vec::new();
        for palette in Palette::ALL {
            for dark in [false, true] {
                let set = tokens(palette, dark);
                for (name, value) in set.entries() {
                    if name != "--shadow" {
                        assert!(
                            value.len() == 7 && Rgb::parse_hex(value).is_some(),
                            "{} {name}: {value}",
                            palette.name()
                        );
                    }
                }
                assert!(!seen.contains(set), "{} {dark}: a copy", palette.name());
                seen.push(*set);
            }
        }
        // Every check names a token.
        for check in CHECKS {
            assert!(ABA_LIGHT.get(check.fg).is_some(), "{}", check.fg);
            assert!(ABA_LIGHT.get(check.bg).is_some(), "{}", check.bg);
        }
    }

    #[test]
    fn aba_keeps_the_values_of_03() {
        // The 0.3 stylesheet's light and dark sets (only control_border is new).
        assert_eq!(ABA_LIGHT.primary, "#2f6b3a");
        assert_eq!(ABA_LIGHT.bg, "#f6f5f0");
        assert_eq!(ABA_LIGHT.border, "#d6d4c9");
        assert_eq!(ABA_DARK.bg, "#141713");
        assert_eq!(ABA_DARK.primary, "#8fcf98");
        assert_eq!(ABA_DARK.warn_text, "#f5cf9f");
        assert_eq!(theme_color(Palette::Aba, false), "#2f6b3a");
        assert_eq!(theme_color(Palette::Aba, true), "#141713");
    }

    #[test]
    fn the_theme_color_follows_a_picked_scheme() {
        assert_eq!(
            theme_color_metas(Look::new(Scheme::Dark, Palette::Ember)),
            [("#0b0f14", None)]
        );
        assert_eq!(
            theme_color_metas(Look::palette(Palette::Ocean)),
            [
                ("#1d5fa8", Some("(prefers-color-scheme: light)")),
                ("#0d1520", Some("(prefers-color-scheme: dark)")),
            ]
        );
    }

    #[test]
    fn the_generated_css_holds_every_set_once_per_place() {
        let css = generated_css().expect("the table generates the file");
        assert!(css.starts_with("/* Owner: W5 (themes)."));
        for forbidden in [
            "url(",
            "@import",
            "@font-face",
            "http:",
            "https:",
            "//",
            "!important",
        ] {
            assert!(!css.contains(forbidden), "{forbidden}");
        }
        for palette in Palette::ALL {
            let name = palette.name();
            let light = tokens(palette, false);
            let dark = tokens(palette, true);
            // Each set once per place: light; dark for the system (indented in its media
            // query); dark picked.
            let block = |set: &Tokens| {
                set.entries()
                    .iter()
                    .map(|(n, v)| format!("  {n}: {v};\n"))
                    .collect::<String>()
            };
            assert_eq!(css.matches(&block(light)).count(), 1, "{name} light");
            let indented = |set: &Tokens| {
                set.entries()
                    .iter()
                    .map(|(n, v)| format!("    {n}: {v};\n"))
                    .collect::<String>()
            };
            assert_eq!(
                css.matches(&indented(dark)).count(),
                1,
                "{name} dark, system"
            );
            assert_eq!(css.matches(&block(dark)).count(), 1, "{name} dark, picked");
            assert!(css.contains(&format!("[data-theme=\"dark\"][data-palette=\"{name}\"]")));
            assert!(css.contains(&format!(
                "[data-theme=\"light\"] [data-palette=\"{name}\"]:not([data-theme])"
            )));
        }
        // aba is also every page without a palette (and every 0.3 app).
        assert!(css.contains("\n:root,\n[data-palette=\"aba\"],\n:root[data-theme=\"light\"],"));
        assert!(css.contains(
            "\n:root[data-theme=\"dark\"],\n[data-theme=\"dark\"][data-palette=\"aba\"],"
        ));
        // Braces balance.
        assert_eq!(css.matches('{').count(), css.matches('}').count());
    }
}

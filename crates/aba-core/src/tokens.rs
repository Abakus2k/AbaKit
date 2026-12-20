//! The one source of the token values: a table of every palette times both
//! variants (light, dark), from which `assets/theme/00-tokens.css` is generated
//! (`cargo xtask css`, [`generated_css`]) and committed; `crates/xtask/tests/committed.rs` fails
//! when the committed file differs from the generator's output. A test checks the contrast of
//! every palette times variant ([`CHECKS`], at least 4.5:1 for text and 3:1 for the focus ring
//! and the borders of controls; the `contrast` palette at least 7:1 and 4.5:1).
//!
//! A new token: a field in [`Tokens`], its value in every set, its name in [`Tokens::entries`],
//! then `cargo xtask css`. The chart and data colours (0.6.0: `--series-0` to `--series-8`,
//! `--seq-0` to `--seq-4`, `--div-m3` to `--div-p3`) are one [`DataColours`] per scheme
//! (`DATA_LIGHT`, `DATA_DARK`, and `CONTRAST_DATA_LIGHT`, `CONTRAST_DATA_DARK`), which the sets
//! point to; `contrast::tests` holds them to the colour vision, contrast and text gates.
//!
//! A new palette: a [`Palette`] variant, its two sets in [`tokens`], its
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
    /// A good state as a word, a number or an icon on the page or a card (0.5.3, for an app's
    /// own rules: a correct answer, a gain, a done mark).
    pub ok: &'static str,
    /// The background of a good note or box (0.5.3).
    pub ok_bg: &'static str,
    /// Text on `ok_bg` (0.5.3).
    pub ok_text: &'static str,
    /// Information that is neither good nor bad, as a word, a number or an icon on the page or
    /// a card (0.5.3, for an app's own rules: a hint, a rest, a reference line).
    pub info: &'static str,
    /// The background of an information note or box (0.5.3).
    pub info_bg: &'static str,
    /// Text on `info_bg` (0.5.3).
    pub info_text: &'static str,
    /// The shadow of cards, toasts and sheets.
    pub shadow: &'static str,
    /// The dim layer behind a popup that takes the page's place: a menu, a sheet, an image viewer
    /// (0.9.0). A `rgb(0 0 0 / a)` colour, not a hex one; the kit's Sheet draws its backdrop with it.
    pub scrim: &'static str,
    /// The stronger dim layer, for a viewer that should hide the page almost completely (0.9.0).
    pub scrim_strong: &'static str,
    /// The colours of the charts and the data widgets (0.6.0): the series, the sequential and
    /// the diverging steps. The same in four palettes (a series keeps its colour in every
    /// look); the `contrast` palette has its own deeper set.
    pub data: &'static DataColours,
}

/// The colours the charts and the data widgets draw with (0.6.0; the table is
/// docs/charts.md section 3). Every value is a `#rrggbb` colour. The gates of
/// `contrast::tests` hold them: colour vision difference between neighbours, 3:1 marks on every
/// surface (4.5:1 in the `contrast` palette), body text on every step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataColours {
    /// `--series-0` (the neutral context line: a ninth series and beyond, a reference line)
    /// and `--series-1` to `--series-8` (the categorical colours, in the order that keeps them
    /// apart under colour vision deficiency).
    pub series: [&'static str; 9],
    /// `--seq-0` (no value) to `--seq-4`: one hue, five steps; a heat tile's background.
    pub seq: [&'static str; 5],
    /// `--div-m3`, `--div-m2`, `--div-m1`, `--div-0`, `--div-p1`, `--div-p2`, `--div-p3`: the
    /// danger side, a grey middle, the ok side; a heat tile's background.
    pub div: [&'static str; 7],
}

/// The number of tokens of the base set (`bg` to `scrim_strong`).
pub const BASE_COUNT: usize = 26;

/// The number of tokens of one set: the base set, the 9 series, 5 sequential and 7 diverging
/// steps.
pub const TOKEN_COUNT: usize = BASE_COUNT + 9 + 5 + 7;

/// The tokens the theme declares for an app's own rules and the kit's stylesheet does not use.
/// Empty from 0.6.0 to 0.8.0 (the six status tokens of 0.5.3 are drawn by the kit's own `ok` and
/// `info` badges and `ok` notices); since 0.9.0 it names `--scrim-strong`, the stronger dim
/// layer behind an app's full-screen image viewer (the kit's own Sheet draws `--scrim`).
pub const FOR_THE_APP: [&str; 1] = ["--scrim-strong"];

/// The custom property of each field.
const NAMES: [&str; TOKEN_COUNT] = [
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
    "--ok",
    "--ok-bg",
    "--ok-text",
    "--info",
    "--info-bg",
    "--info-text",
    "--shadow",
    "--scrim",
    "--scrim-strong",
    "--series-0",
    "--series-1",
    "--series-2",
    "--series-3",
    "--series-4",
    "--series-5",
    "--series-6",
    "--series-7",
    "--series-8",
    "--seq-0",
    "--seq-1",
    "--seq-2",
    "--seq-3",
    "--seq-4",
    "--div-m3",
    "--div-m2",
    "--div-m1",
    "--div-0",
    "--div-p1",
    "--div-p2",
    "--div-p3",
];

impl Tokens {
    /// Every token as `(custom property, value)`, in the order of the stylesheet.
    pub const fn entries(&self) -> [(&'static str, &'static str); TOKEN_COUNT] {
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
            self.ok,
            self.ok_bg,
            self.ok_text,
            self.info,
            self.info_bg,
            self.info_text,
            self.shadow,
            self.scrim,
            self.scrim_strong,
        ];
        let mut out = [("", ""); TOKEN_COUNT];
        let mut i = 0;
        while i < BASE_COUNT {
            out[i] = (NAMES[i], values[i]);
            i += 1;
        }
        let mut k = 0;
        while k < 9 {
            out[i] = (NAMES[i], self.data.series[k]);
            i += 1;
            k += 1;
        }
        k = 0;
        while k < 5 {
            out[i] = (NAMES[i], self.data.seq[k]);
            i += 1;
            k += 1;
        }
        k = 0;
        while k < 7 {
            out[i] = (NAMES[i], self.data.div[k]);
            i += 1;
            k += 1;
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

/// The chart and data colours of aba, ember, ocean and plum in light (0.6.0). The series start
/// from the validated reference order (`#257de0 #f47230 #00b894 #f2a600 #ee7fac #008a17
/// #6a4ce2 #ec4647`); slots 2 to 5 are darkened until each is at least 3:1 on every light
/// surface of the five palettes, and slot 5 (the pink) is moved towards lilac, because the
/// darkened yellow and pink were 3.6 apart for a tritan eye (the gate wants 8). Slot 0 is a
/// neutral grey. The sequential ramp is one blue (OKLCH hue 255) from a pale grey ("no
/// value"), the diverging one red, grey, green; body text reads at least 4.5:1 on every step.
pub const DATA_LIGHT: DataColours = DataColours {
    series: [
        "#767676", "#257de0", "#d86429", "#00987a", "#b57b00", "#9c7aab", "#008a17", "#6a4ce2",
        "#ec4647",
    ],
    seq: ["#ebeff4", "#c8e0ff", "#9dc7fe", "#75aef5", "#5294e6"],
    div: [
        "#f49287", "#fbb7af", "#fedbd6", "#ebeff4", "#d1edd4", "#a3dbaa", "#79c685",
    ],
};

/// The chart and data colours of aba, ember, ocean and plum in dark (0.6.0): the reference
/// order as it is (every slot is at least 3.8:1 on every dark surface), a lighter neutral grey,
/// the ramps as dark tints under light text.
pub const DATA_DARK: DataColours = DataColours {
    series: [
        "#8a8a8a", "#338ced", "#e76624", "#00a888", "#d28e05", "#e24d8b", "#0aac23", "#9887ef",
        "#eb6263",
    ],
    seq: ["#24272a", "#213651", "#204674", "#255691", "#2b64a8"],
    div: [
        "#7e3731", "#66302a", "#4c2b27", "#26292d", "#253c28", "#264c2c", "#2b5c34",
    ],
};

/// The `contrast` palette in light: its own deeper series (4.5:1 on its surfaces), and tints
/// light enough for black text at 7:1.
pub const CONTRAST_DATA_LIGHT: DataColours = DataColours {
    series: [
        "#666666", "#1f6dc5", "#b15120", "#007c63", "#936300", "#a52f6f", "#007f14", "#6f47e6",
        "#c6393a",
    ],
    seq: ["#eef2f7", "#d3e7ff", "#b0d4ff", "#92c1fd", "#79b1f9"],
    div: [
        "#f8a59b", "#fcc0b8", "#fbdcd8", "#eef2f7", "#d4ecd6", "#b0dfb6", "#91d099",
    ],
};

/// The `contrast` palette in dark: the dark series (at least 4.5:1 on black and `#1a1a1a`) and
/// tints dark enough for white text at 7:1.
pub const CONTRAST_DATA_DARK: DataColours = DataColours {
    series: [
        "#8a8a8a", "#338ced", "#e76624", "#00a888", "#d28e05", "#e24d8b", "#0aac23", "#9887ef",
        "#eb6263",
    ],
    seq: ["#181b1e", "#172a41", "#15365d", "#174276", "#1c508d"],
    div: [
        "#72302a", "#5c2924", "#422521", "#1f2225", "#203322", "#204426", "#25532e",
    ],
};

const SHADOW_LIGHT: &str = "0 1px 2px rgb(0 0 0 / 0.05), 0 4px 18px rgb(0 0 0 / 0.05)";
const SHADOW_DARK: &str = "0 1px 2px rgb(0 0 0 / 0.4)";

// The scrims (0.9.0): black at an alpha, per scheme. Light keeps the 50 % the Sheet always had;
// a dark page needs more to dim; the `contrast` palette dims harder in both.
const SCRIM_LIGHT: &str = "rgb(0 0 0 / 0.5)";
const SCRIM_STRONG_LIGHT: &str = "rgb(0 0 0 / 0.8)";
const SCRIM_DARK: &str = "rgb(0 0 0 / 0.6)";
const SCRIM_STRONG_DARK: &str = "rgb(0 0 0 / 0.85)";
const SCRIM_CONTRAST_LIGHT: &str = "rgb(0 0 0 / 0.7)";
const SCRIM_CONTRAST_DARK: &str = "rgb(0 0 0 / 0.8)";
const SCRIM_STRONG_CONTRAST: &str = "rgb(0 0 0 / 0.92)";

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
    ok: "#2b6e3f",
    ok_bg: "#e1f0df",
    ok_text: "#1d4a25",
    info: "#1f5a9e",
    info_bg: "#e3eaf6",
    info_text: "#22406c",
    shadow: SHADOW_LIGHT,
    scrim: SCRIM_LIGHT,
    scrim_strong: SCRIM_STRONG_LIGHT,
    data: &DATA_LIGHT,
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
    ok: "#7fd08f",
    ok_bg: "#20362a",
    ok_text: "#c9ebce",
    info: "#8ab8f0",
    info_bg: "#1c2a3d",
    info_text: "#cfe0f7",
    shadow: SHADOW_DARK,
    scrim: SCRIM_DARK,
    scrim_strong: SCRIM_STRONG_DARK,
    data: &DATA_DARK,
};

/// ember, light (0.5.3): an app's former light look, orange on cool grey. Its values
/// token by token (text-dim is `muted`, surface-alt `surface_2`, its accent the focus ring as
/// in that app; a tint is its colour at 12 to 14 % on white, the warning's at 14 % like the
/// others); where a check failed, only that token is darker in HSL lightness, in steps of 0.5 %
/// as far as the check needs: `control_border` (border-strong #c5ced9), `primary` (#e8632f),
/// `primary_strong` (#c94f1f), `focus` (the accent #e8632f, below 3:1 on `surface_2` and the
/// tints), `danger` (#dc2626), `warn_text` (#d97706), `ok` and `ok_text` (#16a34a),
/// `info_text` (#2563eb). CHANGELOG 0.5.3 lists the steps.
pub const EMBER_LIGHT: Tokens = Tokens {
    bg: "#f6f7f9",
    surface: "#ffffff",
    surface_2: "#eef1f5",
    text: "#111827",
    muted: "#5b6776",
    border: "#dfe4ea",
    control_border: "#7d91aa",
    primary: "#c64816",
    primary_strong: "#b7481c",
    on_primary: "#ffffff",
    primary_soft: "#fce9e2",
    focus: "#e6571f",
    danger: "#cd2121",
    on_danger: "#ffffff",
    danger_soft: "#fbe5e5",
    warn_bg: "#faecdc",
    warn_text: "#a25904",
    ok: "#11813b",
    ok_bg: "#def2e6",
    ok_text: "#117b38",
    info: "#2563eb",
    info_bg: "#e0e9fc",
    info_text: "#1c5cea",
    shadow: SHADOW_LIGHT,
    scrim: SCRIM_LIGHT,
    scrim_strong: SCRIM_STRONG_LIGHT,
    data: &DATA_LIGHT,
};

/// ember, dark (0.5.3): an app's former dark look, orange on deep blue. Its values
/// token by token; `control_border` is its text-faint (its border-strong #3b4756 is 2.03:1 on
/// the page, below the 3:1 a control's edge needs), the nearest old value on purpose and not a
/// stepped one (border-strong lightened in 0.5 % steps would stop at #56677d: 3.03:1 on
/// `surface`, but 2.15:1 on the warning tint where text-faint has 2.32:1); the focus ring its
/// accent (as in that app), `on_danger` its text on the accent, a tint its colour at 16 % (the
/// rest's 18 %) on `surface`, the warning's tint made the same way.
pub const EMBER_DARK: Tokens = Tokens {
    bg: "#0b0f14",
    surface: "#141a22",
    surface_2: "#1b232d",
    text: "#e8edf2",
    muted: "#94a1b0",
    border: "#2a3441",
    control_border: "#5f6c7b",
    primary: "#ff7a45",
    primary_strong: "#ff9366",
    on_primary: "#1a0b04",
    primary_soft: "#3a2928",
    focus: "#ff7a45",
    danger: "#f87171",
    on_danger: "#1a0b04",
    danger_soft: "#38282f",
    warn_bg: "#393422",
    warn_text: "#fbbf24",
    ok: "#4ade80",
    ok_bg: "#1d3931",
    ok_text: "#4ade80",
    info: "#60a5fa",
    info_bg: "#223349",
    info_text: "#60a5fa",
    shadow: SHADOW_DARK,
    scrim: SCRIM_DARK,
    scrim_strong: SCRIM_STRONG_DARK,
    data: &DATA_DARK,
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
    ok: "#1f6e48",
    ok_bg: "#dff1e7",
    ok_text: "#175a37",
    info: "#0e6575",
    info_bg: "#ddf1f4",
    info_text: "#0b4d59",
    shadow: SHADOW_LIGHT,
    scrim: SCRIM_LIGHT,
    scrim_strong: SCRIM_STRONG_LIGHT,
    data: &DATA_LIGHT,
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
    ok: "#7fd6a6",
    ok_bg: "#173426",
    ok_text: "#c4eed6",
    info: "#6fd0dd",
    info_bg: "#123540",
    info_text: "#c2eef3",
    shadow: SHADOW_DARK,
    scrim: SCRIM_DARK,
    scrim_strong: SCRIM_STRONG_DARK,
    data: &DATA_DARK,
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
    ok: "#2b6e47",
    ok_bg: "#e2f2e8",
    ok_text: "#1d5434",
    info: "#2256a3",
    info_bg: "#e2eaf7",
    info_text: "#1d4479",
    shadow: SHADOW_LIGHT,
    scrim: SCRIM_LIGHT,
    scrim_strong: SCRIM_STRONG_LIGHT,
    data: &DATA_LIGHT,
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
    ok: "#7fd6a0",
    ok_bg: "#1d3328",
    ok_text: "#c6efd4",
    info: "#93bdf5",
    info_bg: "#1e2a40",
    info_text: "#d0e1f9",
    shadow: SHADOW_DARK,
    scrim: SCRIM_DARK,
    scrim_strong: SCRIM_STRONG_DARK,
    data: &DATA_DARK,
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
    ok: "#00561c",
    ok_bg: "#e0f5e4",
    ok_text: "#003d14",
    info: "#004a66",
    info_bg: "#e0f2ff",
    info_text: "#002a4d",
    shadow: "none",
    scrim: SCRIM_CONTRAST_LIGHT,
    scrim_strong: SCRIM_STRONG_CONTRAST,
    data: &CONTRAST_DATA_LIGHT,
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
    ok: "#5dff8a",
    ok_bg: "#00300f",
    ok_text: "#b3ffc8",
    info: "#66d9ff",
    info_bg: "#002838",
    info_text: "#c2efff",
    shadow: "none",
    scrim: SCRIM_CONTRAST_DARK,
    scrim_strong: SCRIM_STRONG_CONTRAST,
    data: &CONTRAST_DATA_DARK,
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
    check(
        "--text",
        "--warn-bg",
        4.5,
        "the title of a warning-toned row",
    ),
    check("--warn-text", "--bg", 4.5, "a warning fact (0.8.0)"),
    check(
        "--warn-text",
        "--surface",
        4.5,
        "a warning fact on a card or in a tip (0.8.0)",
    ),
    check("--ok", "--bg", 4.5, "a good word, number or icon"),
    check("--ok", "--surface", 4.5, "a good word on a card"),
    check("--ok-text", "--ok-bg", 4.5, "a good note"),
    check("--text", "--ok-bg", 4.5, "body text in a good box"),
    check("--info", "--bg", 4.5, "an information word, number or icon"),
    check("--info", "--surface", 4.5, "an information word on a card"),
    check("--info-text", "--info-bg", 4.5, "an information note"),
    check(
        "--text",
        "--info-bg",
        4.5,
        "body text in an information box",
    ),
    check("--focus", "--bg", 3.0, "the focus ring"),
    check("--focus", "--surface", 3.0, "the focus ring on a card"),
    check(
        "--focus",
        "--surface-2",
        3.0,
        "the focus ring on the second surface",
    ),
    check(
        "--focus",
        "--primary-soft",
        3.0,
        "the focus ring on a pressed option or the current tab",
    ),
    check("--focus", "--warn-bg", 3.0, "the focus ring in a warning"),
    check(
        "--focus",
        "--danger-soft",
        3.0,
        "the focus ring in the error box or an armed confirmation",
    ),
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
/* Owner: shared. The design tokens of every palette in light and dark. GENERATED by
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
         :root {\n  --radius: 14px;\n  --pill-radius: 16px;\n  --nav-h: 64px;\n  --safe-b: env(safe-area-inset-bottom, 0px);\n  \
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
                    if !matches!(name, "--shadow" | "--scrim" | "--scrim-strong") {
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
    fn the_scrims_are_black_at_an_alpha_and_the_strong_one_dims_more() {
        fn alpha(value: &str) -> f64 {
            let inner = value
                .strip_prefix("rgb(0 0 0 / ")
                .and_then(|rest| rest.strip_suffix(')'))
                .unwrap_or_else(|| panic!("{value}"));
            inner.parse().unwrap()
        }
        for palette in Palette::ALL {
            for dark in [false, true] {
                let set = tokens(palette, dark);
                let (scrim, strong) = (alpha(set.scrim), alpha(set.scrim_strong));
                assert!(
                    0.4 <= scrim && scrim < strong && strong <= 0.95,
                    "{} {dark}: {scrim} {strong}",
                    palette.name()
                );
                assert_eq!(set.get("--scrim"), Some(set.scrim));
                assert_eq!(set.get("--scrim-strong"), Some(set.scrim_strong));
            }
        }
        // The Sheet's backdrop of 0.8.0 was 50 % black: light keeps it.
        assert_eq!(ABA_LIGHT.scrim, "rgb(0 0 0 / 0.5)");
        // A dark page needs a deeper layer than a light one to be dimmed as much.
        assert!(alpha(ABA_DARK.scrim) > alpha(ABA_LIGHT.scrim));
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
    fn ember_is_an_apps_former_look() {
        // Dark: the old values token by token (its text-faint as a control's edge, its accent
        // as the focus ring, its tints at 16 % on the surface).
        let dark = (
            EMBER_DARK.bg,
            EMBER_DARK.surface,
            EMBER_DARK.surface_2,
            EMBER_DARK.border,
            EMBER_DARK.control_border,
            EMBER_DARK.text,
            EMBER_DARK.muted,
        );
        assert_eq!(
            dark,
            (
                "#0b0f14", "#141a22", "#1b232d", "#2a3441", "#5f6c7b", "#e8edf2", "#94a1b0"
            )
        );
        assert_eq!(
            (
                EMBER_DARK.primary,
                EMBER_DARK.primary_strong,
                EMBER_DARK.on_primary,
                EMBER_DARK.focus,
                EMBER_DARK.danger,
                EMBER_DARK.warn_text,
                EMBER_DARK.ok,
                EMBER_DARK.info,
            ),
            (
                "#ff7a45", "#ff9366", "#1a0b04", "#ff7a45", "#f87171", "#fbbf24", "#4ade80",
                "#60a5fa"
            )
        );
        assert_eq!(EMBER_DARK.primary_soft, "#3a2928");
        // Light: the cool grey and white of the old look; the accent, the focus ring and the
        // status colours only as much darker as their checks need.
        assert_eq!(
            (
                EMBER_LIGHT.bg,
                EMBER_LIGHT.surface,
                EMBER_LIGHT.surface_2,
                EMBER_LIGHT.border,
                EMBER_LIGHT.text,
                EMBER_LIGHT.muted,
                EMBER_LIGHT.focus,
            ),
            (
                "#f6f7f9", "#ffffff", "#eef1f5", "#dfe4ea", "#111827", "#5b6776", "#e6571f"
            )
        );
        assert_eq!(
            (
                EMBER_LIGHT.control_border,
                EMBER_LIGHT.primary,
                EMBER_LIGHT.primary_strong,
                EMBER_LIGHT.danger,
                EMBER_LIGHT.warn_text,
                EMBER_LIGHT.ok,
                EMBER_LIGHT.info,
            ),
            (
                "#7d91aa", "#c64816", "#b7481c", "#cd2121", "#a25904", "#11813b", "#2563eb"
            )
        );
        // The browser bar: the accent in light, the page in dark.
        assert_eq!(theme_color(Palette::Ember, false), "#c64816");
        assert_eq!(theme_color(Palette::Ember, true), "#0b0f14");
        // The old light accent fails as a link and under white text; the darker one passes
        // (the whole table passes in every_palette_passes_the_contrast_checks).
        let ratio = |a: &str, b: &str| {
            crate::contrast::ratio(Rgb::parse_hex(a).unwrap(), Rgb::parse_hex(b).unwrap())
        };
        assert!(ratio("#e8632f", EMBER_LIGHT.bg) < 4.5);
        assert!(ratio(EMBER_LIGHT.primary, EMBER_LIGHT.bg) >= 4.5);
        assert!(ratio("#c5ced9", EMBER_LIGHT.surface) < 3.0);
        assert!(ratio("#3b4756", EMBER_DARK.bg) < 3.0);
        // The old accent as the focus ring is below 3:1 on the tints the kit puts focusable
        // controls on; seven steps darker passes there, six do not.
        assert!(ratio("#e8632f", EMBER_LIGHT.danger_soft) < 3.0);
        assert!(ratio("#e8632f", EMBER_LIGHT.surface_2) < 3.0);
        assert!(ratio("#e65921", EMBER_LIGHT.danger_soft) < 3.0);
        assert!(ratio(EMBER_LIGHT.focus, EMBER_LIGHT.danger_soft) >= 3.0);
    }

    #[test]
    fn the_status_tokens_are_in_every_set() {
        const STATUS: [&str; 6] = [
            "--ok",
            "--ok-bg",
            "--ok-text",
            "--info",
            "--info-bg",
            "--info-text",
        ];
        assert_eq!(FOR_THE_APP, ["--scrim-strong"]);
        for palette in Palette::ALL {
            for dark in [false, true] {
                let set = tokens(palette, dark);
                for name in STATUS {
                    assert!(set.get(name).is_some(), "{} {name}", palette.name());
                }
                // Good and information are two colours, and neither is the danger colour.
                assert_ne!(set.ok, set.info, "{}", palette.name());
                assert_ne!(set.ok, set.danger, "{}", palette.name());
            }
        }
        for name in STATUS {
            assert!(
                CHECKS.iter().any(|c| c.fg == name || c.bg == name),
                "{name} has no check"
            );
        }
        assert_eq!(NAMES.len(), TOKEN_COUNT);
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
        assert!(css.starts_with("/* Owner: shared."));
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

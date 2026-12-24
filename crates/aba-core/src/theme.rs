//! A theme is a named palette times a scheme:
//!
//! - [`Scheme`]: system, light or dark; written as `data-theme="light|dark"` on `<html>` (no
//!   attribute for system), as in 0.3, so a 0.3 app keeps working.
//! - [`Palette`]: the colours; written as `data-palette="<name>"` on `<html>`. Every palette has
//!   a light and a dark variant ([`crate::tokens`]). `aba` (the green look of 0.3) is the default.
//! - [`Look`]: what a page shows (a scheme and a palette); [`ThemeChoice`]: what the person
//!   picked (either part may be unpicked, and then the app's default [`Look`] decides).
//!
//! The one preference every app reads and writes is the cookie [`COOKIE_NAME`]. Its value is
//! [`ThemeChoice::cookie_value`] (`scheme=dark&palette=ember`, an unpicked part left out); on a
//! host under [`SHARED_DOMAIN`] it is written with `Domain=abaserver.net`, so a choice in one app
//! applies to every app ([`cookie_domain`], [`set_cookie_headers`]). aba-kit's maud pages read it
//! from the request, aba-ui reads and writes `document.cookie`, and `aba-boot.js` (the same rules
//! in JavaScript) applies it before the first paint. docs/themes.md is the whole picture.
//!
//! One app may have a theme of its own instead: a second cookie for its address only
//! ([`own_cookie_name`]), read before the shared one ([`StoredTheme`]).
//!
//! ```
//! use aba_core::theme::{Look, Palette, Scheme, ThemeChoice};
//!
//! // The person picked dark in one app and never a palette.
//! let choice = ThemeChoice::parse("scheme=dark");
//! assert_eq!(choice.cookie_value(), "scheme=dark");
//! // An app whose default palette is ember shows ember in dark.
//! let look = choice.look(Look::from(Palette::Ember));
//! assert_eq!((look.scheme, look.palette), (Scheme::Dark, Palette::Ember));
//! ```

use crate::texts::themes::Themes;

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

    /// The scheme's name for a person (`themes.scheme_*`).
    pub const fn text(self, texts: &Themes) -> &'static str {
        match self {
            Scheme::System => texts.scheme_system,
            Scheme::Light => texts.scheme_light,
            Scheme::Dark => texts.scheme_dark,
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
    /// High contrast, for accessibility: every text at least 7:1.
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

    /// The palette's name for a person (`themes.palette_*`).
    pub const fn text(self, texts: &Themes) -> &'static str {
        match self {
            Palette::Aba => texts.palette_aba,
            Palette::Ember => texts.palette_ember,
            Palette::Ocean => texts.palette_ocean,
            Palette::Plum => texts.palette_plum,
            Palette::Contrast => texts.palette_contrast,
        }
    }
}

/// What a page shows: a scheme and a palette. The default is the look of 0.3 (the system's
/// scheme, the aba palette); an app's own default is a `Look` too (`Look::from(Palette::Ember)`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Look {
    pub scheme: Scheme,
    pub palette: Palette,
}

impl Look {
    /// A look.
    pub const fn new(scheme: Scheme, palette: Palette) -> Look {
        Look { scheme, palette }
    }

    /// The system's scheme in `palette`: an app's default when it only names its palette.
    pub const fn palette(palette: Palette) -> Look {
        Look {
            scheme: Scheme::System,
            palette,
        }
    }
}

impl From<Palette> for Look {
    fn from(palette: Palette) -> Look {
        Look::palette(palette)
    }
}

impl From<Scheme> for Look {
    fn from(scheme: Scheme) -> Look {
        Look {
            scheme,
            palette: Palette::default(),
        }
    }
}

/// What the person picked: either part may be unpicked (`None`), and then the app's default
/// decides ([`ThemeChoice::look`]). The value of the [`COOKIE_NAME`] cookie.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct ThemeChoice {
    pub scheme: Option<Scheme>,
    pub palette: Option<Palette>,
}

impl ThemeChoice {
    /// Nothing picked.
    pub const NONE: ThemeChoice = ThemeChoice {
        scheme: None,
        palette: None,
    };

    /// Both parts picked.
    pub const fn new(scheme: Scheme, palette: Palette) -> ThemeChoice {
        ThemeChoice {
            scheme: Some(scheme),
            palette: Some(palette),
        }
    }

    /// Whether nothing is picked.
    pub const fn is_empty(self) -> bool {
        self.scheme.is_none() && self.palette.is_none()
    }

    /// The cookie's value read back: `scheme=dark&palette=ember` (either part may be missing).
    /// Lenient, because the cookie is shared by apps on different kit versions: an unknown word
    /// leaves its part unpicked, an unknown key is skipped, and anything unreadable is
    /// [`ThemeChoice::NONE`].
    pub fn parse(value: &str) -> ThemeChoice {
        let mut choice = ThemeChoice::NONE;
        for part in value.trim().trim_matches('"').split('&') {
            match part.split_once('=') {
                Some(("scheme", word)) => choice.scheme = Scheme::parse(word),
                Some(("palette", word)) => choice.palette = Palette::parse(word),
                _ => {}
            }
        }
        choice
    }

    /// The cookie's value: `scheme=<word>&palette=<name>`, an unpicked part left out (empty when
    /// nothing is picked). Only `[a-z=&]`: a valid cookie value without quoting.
    pub fn cookie_value(self) -> String {
        let mut parts = Vec::new();
        if let Some(scheme) = self.scheme {
            parts.push(format!("scheme={}", scheme.as_str()));
        }
        if let Some(palette) = self.palette {
            parts.push(format!("palette={}", palette.name()));
        }
        parts.join("&")
    }

    /// The look this choice gives in an app whose default is `default`.
    pub fn look(self, default: impl Into<Look>) -> Look {
        let default = default.into();
        Look {
            scheme: self.scheme.unwrap_or(default.scheme),
            palette: self.palette.unwrap_or(default.palette),
        }
    }

    /// This choice with `scheme` picked.
    pub const fn with_scheme(self, scheme: Scheme) -> ThemeChoice {
        ThemeChoice {
            scheme: Some(scheme),
            palette: self.palette,
        }
    }

    /// This choice with `palette` picked.
    pub const fn with_palette(self, palette: Palette) -> ThemeChoice {
        ThemeChoice {
            scheme: self.scheme,
            palette: Some(palette),
        }
    }

    /// This choice with the parts `other` picks picked over.
    pub fn merged(self, other: ThemeChoice) -> ThemeChoice {
        ThemeChoice {
            scheme: other.scheme.or(self.scheme),
            palette: other.palette.or(self.palette),
        }
    }
}

/// A look with both parts picked.
impl From<Look> for ThemeChoice {
    fn from(look: Look) -> ThemeChoice {
        ThemeChoice::new(look.scheme, look.palette)
    }
}

/// The cookie that holds the person's theme for every app.
pub const COOKIE_NAME: &str = "aba_theme";

/// Where the theme picker's form posts (aba-kit's theme router stores the choice and comes back;
/// `GET` is aba-kit's theme page).
pub const THEME_PATH: &str = "/aba/theme";

/// The start of the name of the cookie that holds one app's own theme ([`own_cookie_name`]).
pub const OWN_COOKIE_NAME: &str = "aba_theme_app";

/// How long the cookie lives, in seconds (`Max-Age`): one year, renewed with every choice.
pub const COOKIE_MAX_AGE: u32 = 365 * 24 * 60 * 60;

/// The domain the apps share: on a host under it the cookie is written for the whole domain.
pub const SHARED_DOMAIN: &str = "abaserver.net";

/// The `Domain` attribute for a cookie set on `host` (a host name, maybe with a port):
/// [`SHARED_DOMAIN`] for `abaserver.net` and every host under it (`app.abaserver.net`), `None`
/// (a host-only cookie) for anything else, as `127.0.0.1` or `localhost` in a local run.
pub fn cookie_domain(host: &str) -> Option<&'static str> {
    let host = host.trim();
    // A port goes; an IPv6 literal (`[::1]:8080`) is never under the domain anyway.
    let name = match host.rsplit_once(':') {
        Some((name, port)) if !name.contains(':') && port.bytes().all(|b| b.is_ascii_digit()) => {
            name
        }
        _ => host,
    };
    let name = name.trim_end_matches('.').to_ascii_lowercase();
    let shared = name == SHARED_DOMAIN
        || name
            .strip_suffix(SHARED_DOMAIN)
            .is_some_and(|rest| rest.ends_with('.') && rest.len() > 1);
    shared.then_some(SHARED_DOMAIN)
}

/// The port in `host` (`127.0.0.1:8329`, `[::1]:8080`); `None` without one, for anything that is
/// no address with a port, and for 80 and 443: a browser leaves the usual port out, and a proxy may
/// write it.
fn named_port(host: &str) -> Option<u16> {
    let host = host.trim();
    let port = match host.strip_prefix('[') {
        Some(ipv6) => ipv6.split_once(']')?.1.strip_prefix(':')?,
        None => {
            host.split_once(':')
                .filter(|(name, _)| !name.contains(['[', ']']))?
                .1
        }
    };
    // Digits only: `parse` alone takes a sign, and an IPv6 address without brackets has no port.
    if port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    port.parse()
        .ok()
        .filter(|port| !matches!(port, 0 | 80 | 443))
}

/// The name of the cookie that holds the own theme of the app at `host` (the `Host` header, or
/// `location.host`): [`OWN_COOKIE_NAME`], and with a port that port after it. Cookies do not
/// separate ports, so without it all apps on `127.0.0.1` would share one "own" theme.
///
/// ```
/// use aba_core::theme::own_cookie_name;
///
/// assert_eq!(own_cookie_name("app.abaserver.net"), "aba_theme_app");
/// assert_eq!(own_cookie_name("127.0.0.1:8329"), "aba_theme_app_8329");
/// ```
pub fn own_cookie_name(host: &str) -> String {
    match named_port(host) {
        Some(port) => format!("{OWN_COOKIE_NAME}_{port}"),
        None => OWN_COOKIE_NAME.to_string(),
    }
}

/// The value of the cookie `wanted`; the first one wins.
fn find_named<'a>(cookies: &'a str, wanted: &str) -> Option<&'a str> {
    cookies.split(';').find_map(|pair| {
        let (name, value) = pair.trim().split_once('=')?;
        (name.trim() == wanted).then_some(value.trim())
    })
}

/// The value of the [`COOKIE_NAME`] cookie in a `Cookie:` request header or in
/// `document.cookie` (both are `name=value` pairs separated by `;`); the first one wins.
pub fn find_cookie(cookies: &str) -> Option<&str> {
    find_named(cookies, COOKIE_NAME)
}

/// The choice a `Cookie:` header or `document.cookie` holds ([`ThemeChoice::NONE`] without the
/// cookie).
pub fn choice_from_cookies(cookies: &str) -> ThemeChoice {
    find_cookie(cookies).map_or(ThemeChoice::NONE, ThemeChoice::parse)
}

/// What a browser keeps of the theme for one app: the choice all apps share, and the app's own
/// theme when the person gave it one ("Override the Aba theme"). The own one wins.
///
/// ```
/// use aba_core::theme::{Palette, Scheme, StoredTheme, ThemeChoice};
///
/// let cookies = "aba_theme=scheme=light; aba_theme_app_8329=scheme=dark&palette=plum";
/// let here = StoredTheme::from_cookies(cookies, "127.0.0.1:8329");
/// assert_eq!(here.choice(), Some(ThemeChoice::new(Scheme::Dark, Palette::Plum)));
/// // The app on the next port has none of its own.
/// let there = StoredTheme::from_cookies(cookies, "127.0.0.1:8330");
/// assert!(!there.is_own());
/// assert_eq!(there.choice(), Some(ThemeChoice::NONE.with_scheme(Scheme::Light)));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct StoredTheme {
    /// The [`COOKIE_NAME`] cookie; `None` without one.
    pub shared: Option<ThemeChoice>,
    /// The app's own theme ([`own_cookie_name`]); `None` while the app follows the shared one, and
    /// also when no part of the cookie can be read.
    pub own: Option<ThemeChoice>,
}

impl StoredTheme {
    /// Reads both from a `Cookie:` header or `document.cookie`, for the app at `host` (the `Host`
    /// header or `location.host`, with its port).
    pub fn from_cookies(cookies: &str, host: &str) -> StoredTheme {
        StoredTheme {
            shared: find_cookie(cookies).map(ThemeChoice::parse),
            own: find_named(cookies, &own_cookie_name(host))
                .map(ThemeChoice::parse)
                .filter(|own| !own.is_empty()),
        }
    }

    /// Whether the app has a theme of its own.
    pub const fn is_own(self) -> bool {
        self.own.is_some()
    }

    /// The choice that counts in this app: its own, else the shared one. A part an own theme does
    /// not name (a word of a newer kit) shows the app's default, never the shared part.
    pub fn choice(self) -> Option<ThemeChoice> {
        self.own.or(self.shared)
    }
}

/// The cookie line that gives the app at `host` the theme `own` (both parts, always), or takes it
/// away (`None`): one `Set-Cookie` header, or one assignment to `document.cookie`. It never has a
/// `Domain`, so no other host sees it; the shared cookie is not touched.
pub fn own_cookie_header(own: Option<Look>, host: &str, secure: bool) -> String {
    let name = own_cookie_name(host);
    let secure = if secure { "; Secure" } else { "" };
    match own {
        Some(look) => format!(
            "{name}={}; Path=/; Max-Age={COOKIE_MAX_AGE}; SameSite=Lax{secure}",
            ThemeChoice::from(look).cookie_value()
        ),
        None => format!("{name}=; Path=/; Max-Age=0; SameSite=Lax{secure}"),
    }
}

/// The cookie lines that store `choice` for a page on `host`, in order: each is the value of
/// one `Set-Cookie` header, or one assignment to `document.cookie`.
///
/// `Path=/; Max-Age=<one year>; SameSite=Lax`, `Secure` when `secure` (the page came over
/// https), and on a shared host `Domain=abaserver.net`, preceded by a line that deletes a
/// host-only cookie of the same name (so a stale one cannot shadow the shared one).
pub fn set_cookie_headers(choice: ThemeChoice, host: &str, secure: bool) -> Vec<String> {
    let secure = if secure { "; Secure" } else { "" };
    let mut lines = Vec::new();
    let domain = cookie_domain(host);
    if domain.is_some() {
        lines.push(format!(
            "{COOKIE_NAME}=; Path=/; Max-Age=0; SameSite=Lax{secure}"
        ));
    }
    let domain = domain.map_or(String::new(), |d| format!("; Domain={d}"));
    lines.push(format!(
        "{COOKIE_NAME}={}; Path=/; Max-Age={COOKIE_MAX_AGE}; SameSite=Lax{secure}{domain}",
        choice.cookie_value()
    ));
    lines
}

/// The 0.3 `localStorage` value (`system`, `light` or `dark`, what 0.3's `ThemeSwitch` stored
/// under the app's key) as a choice: the scheme picked, the palette not. Anything else is
/// `None`. Read once, when no cookie exists yet (docs/themes.md, "From 0.3").
pub fn legacy_choice(stored: &str) -> Option<ThemeChoice> {
    Scheme::parse(stored.trim()).map(|scheme| ThemeChoice {
        scheme: Some(scheme),
        palette: None,
    })
}

/// The rules of a stylesheet whose `border-radius` is a pill literal (`999px` and the like, 100 px
/// or more) while the rule can hold wrapping text (0.9.0): a piece with such a radius cuts into
/// the words once its text wraps to a second line, so a piece that may hold a sentence takes
/// `var(--pill-radius)` (half the one-line height: one line still looks like a pill, wrapped
/// text becomes a rounded box) or says `white-space: nowrap`. A rule that never holds text (a
/// track, a dot, a switch thumb) is named in `never_text`: a rule whose selector contains one of
/// those words is skipped. Returns the selector of each rule that breaks the rule, written as
/// the stylesheet has it (whitespace folded). The kit tests its own stylesheet with it; an app
/// can run it over its own.
///
/// ```
/// let css = ".tag { border-radius: 999px; } .dot { border-radius: 999px; } .ok { border-radius: 16px; }";
/// assert_eq!(aba_core::theme::wrapping_pill_rules(css, &[".dot"]), [".tag"]);
/// ```
pub fn wrapping_pill_rules(css: &str, never_text: &[&str]) -> Vec<String> {
    // Comments out first, so a brace or a word in one is never read.
    let mut plain = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        plain.push_str(&rest[..start]);
        rest = match rest[start + 2..].find("*/") {
            Some(end) => &rest[start + 2 + end + 2..],
            None => "",
        };
    }
    plain.push_str(rest);
    let mut found = Vec::new();
    // The text between the last `{`, `}` or `;` and a `{` that has no `{` inside is a rule.
    let mut prelude_start = 0;
    let bytes = plain.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                let Some(close) = plain[i + 1..].find('}').map(|n| n + i + 1) else {
                    break;
                };
                let body = &plain[i + 1..close];
                if body.contains('{') {
                    // An at-rule that holds rules: go in.
                    prelude_start = i + 1;
                    i += 1;
                    continue;
                }
                let selector = plain[prelude_start..i]
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
                let pill = body.split(';').any(|decl| {
                    let Some((name, value)) = decl.split_once(':') else {
                        return false;
                    };
                    name.trim() == "border-radius" && has_big_px(value)
                });
                let one_line = body.split(';').any(|decl| {
                    decl.split_once(':').is_some_and(|(name, value)| {
                        name.trim() == "white-space" && value.trim() == "nowrap"
                    })
                });
                if pill && !one_line && !never_text.iter().any(|word| selector.contains(word)) {
                    found.push(selector);
                }
                i = close + 1;
                prelude_start = i;
                continue;
            }
            b'}' | b';' => prelude_start = i + 1,
            _ => {}
        }
        i += 1;
    }
    found
}

/// A `100px` or larger length (or a `vmax`) in a `border-radius` value.
fn has_big_px(value: &str) -> bool {
    value.split_whitespace().any(|word| {
        let word = word.trim_end_matches(',');
        if let Some(n) = word.strip_suffix("px") {
            return n.parse::<f64>().is_ok_and(|n| n >= 100.0);
        }
        word.ends_with("vmax") || word.ends_with("vmin")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texts::themes;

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

    #[test]
    fn every_scheme_and_palette_has_a_text_in_both_languages() {
        assert_eq!(Palette::Contrast.text(&themes::EN), "High contrast");
        assert_eq!(Scheme::Dark.text(&themes::DE), "Dunkel");
        for table in [&themes::EN, &themes::DE] {
            let mut seen: Vec<&str> = Palette::ALL.iter().map(|p| p.text(table)).collect();
            seen.extend(Scheme::ALL.iter().map(|s| s.text(table)));
            let before = seen.len();
            seen.sort_unstable();
            seen.dedup();
            assert_eq!(seen.len(), before, "two names alike: {seen:?}");
        }
    }

    #[test]
    fn a_choice_round_trips_through_its_cookie_value() {
        for scheme in [None, Some(Scheme::System), Some(Scheme::Dark)] {
            for palette in [None, Some(Palette::Aba), Some(Palette::Plum)] {
                let choice = ThemeChoice { scheme, palette };
                let value = choice.cookie_value();
                assert!(
                    value
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b == b'=' || b == b'&'),
                    "{value}"
                );
                assert_eq!(ThemeChoice::parse(&value), choice, "{value}");
            }
        }
        assert_eq!(
            ThemeChoice::new(Scheme::Dark, Palette::Ember).cookie_value(),
            "scheme=dark&palette=ember"
        );
        assert_eq!(ThemeChoice::NONE.cookie_value(), "");
        assert!(ThemeChoice::NONE.is_empty());
    }

    #[test]
    fn a_cookie_of_another_kit_version_is_read_leniently() {
        // The order does not matter, unknown keys and words are skipped.
        assert_eq!(
            ThemeChoice::parse("palette=ocean&scheme=light"),
            ThemeChoice::new(Scheme::Light, Palette::Ocean)
        );
        assert_eq!(
            ThemeChoice::parse("scheme=dark&palette=neon&density=compact"),
            ThemeChoice::NONE.with_scheme(Scheme::Dark)
        );
        assert_eq!(
            ThemeChoice::parse("\"palette=plum\""),
            ThemeChoice::NONE.with_palette(Palette::Plum)
        );
        for junk in [
            "",
            "dark",
            "scheme",
            "scheme=",
            "=dark",
            "&&",
            "scheme=DARK",
        ] {
            assert_eq!(ThemeChoice::parse(junk), ThemeChoice::NONE, "{junk}");
        }
    }

    #[test]
    fn an_unpicked_part_takes_the_apps_default() {
        let ember = Look::from(Palette::Ember);
        assert_eq!(ember, Look::new(Scheme::System, Palette::Ember));
        assert_eq!(ThemeChoice::NONE.look(ember), ember);
        assert_eq!(
            ThemeChoice::NONE.with_scheme(Scheme::Dark).look(ember),
            Look::new(Scheme::Dark, Palette::Ember)
        );
        assert_eq!(
            ThemeChoice::NONE
                .with_palette(Palette::Ocean)
                .look(Scheme::Dark),
            Look::new(Scheme::Dark, Palette::Ocean)
        );
        // A picked "system" overrides an app that is dark by default.
        assert_eq!(
            ThemeChoice::NONE
                .with_scheme(Scheme::System)
                .look(Scheme::Dark),
            Look::default()
        );
        let merged = ThemeChoice::NONE
            .with_scheme(Scheme::Light)
            .merged(ThemeChoice::NONE.with_palette(Palette::Plum));
        assert_eq!(merged, ThemeChoice::new(Scheme::Light, Palette::Plum));
        assert_eq!(
            merged.merged(ThemeChoice::NONE.with_scheme(Scheme::Dark)),
            ThemeChoice::new(Scheme::Dark, Palette::Plum)
        );
    }

    #[test]
    fn the_cookie_is_shared_only_under_the_domain() {
        for shared in [
            "abaserver.net",
            "app.abaserver.net",
            "App.AbaServer.NET",
            "app.abaserver.net:443",
            "a.b.abaserver.net.",
        ] {
            assert_eq!(cookie_domain(shared), Some("abaserver.net"), "{shared}");
        }
        for own in [
            "127.0.0.1",
            "127.0.0.1:8080",
            "localhost",
            "[::1]:8080",
            "notabaserver.net",
            "abaserver.net.evil.example",
            ".abaserver.net",
            "box.example.net",
            "",
        ] {
            assert_eq!(cookie_domain(own), None, "{own}");
        }
    }

    #[test]
    fn the_cookie_is_found_among_others() {
        assert_eq!(
            find_cookie("a=1; aba_theme=scheme=dark; b=2"),
            Some("scheme=dark")
        );
        assert_eq!(find_cookie("aba_theme=palette=plum"), Some("palette=plum"));
        assert_eq!(find_cookie("aba_themes=x; xaba_theme=y"), None);
        assert_eq!(find_cookie(""), None);
        assert_eq!(
            choice_from_cookies("aba_theme=scheme=light&palette=ocean;aba_theme=scheme=dark"),
            ThemeChoice::new(Scheme::Light, Palette::Ocean)
        );
        assert_eq!(choice_from_cookies("other=1"), ThemeChoice::NONE);
    }

    #[test]
    fn the_cookie_lines_follow_the_host_and_the_scheme() {
        let choice = ThemeChoice::new(Scheme::Dark, Palette::Ember);
        assert_eq!(
            set_cookie_headers(choice, "127.0.0.1:3000", false),
            ["aba_theme=scheme=dark&palette=ember; Path=/; Max-Age=31536000; SameSite=Lax"]
        );
        assert_eq!(
            set_cookie_headers(choice, "app.abaserver.net", true),
            [
                "aba_theme=; Path=/; Max-Age=0; SameSite=Lax; Secure",
                "aba_theme=scheme=dark&palette=ember; Path=/; Max-Age=31536000; SameSite=Lax; Secure; Domain=abaserver.net",
            ]
        );
    }

    #[test]
    fn the_own_cookies_name_carries_the_port() {
        for (host, name) in [
            // What a browser sends and what `location.host` says.
            ("abaserver.net", "aba_theme_app"),
            ("app.abaserver.net", "aba_theme_app"),
            ("127.0.0.1", "aba_theme_app"),
            ("127.0.0.1:8329", "aba_theme_app_8329"),
            ("localhost:8080", "aba_theme_app_8080"),
            ("app.abaserver.net:8443", "aba_theme_app_8443"),
            ("127.0.0.1:65535", "aba_theme_app_65535"),
            ("[::1]", "aba_theme_app"),
            ("[::1]:8080", "aba_theme_app_8080"),
            ("[fe80::1%25eth0]:8080", "aba_theme_app_8080"),
            // The usual ports: a proxy may write what the browser leaves out.
            ("app.abaserver.net:443", "aba_theme_app"),
            ("127.0.0.1:80", "aba_theme_app"),
            ("[::1]:443", "aba_theme_app"),
            // Missing or odd: never a broken cookie name.
            ("", "aba_theme_app"),
            (":", "aba_theme_app"),
            (":8329", "aba_theme_app_8329"),
            ("::1", "aba_theme_app"),
            ("::1:8080", "aba_theme_app"),
            ("127.0.0.1:", "aba_theme_app"),
            ("127.0.0.1:0", "aba_theme_app"),
            ("127.0.0.1:65536", "aba_theme_app"),
            ("127.0.0.1:99999999999999999999", "aba_theme_app"),
            ("127.0.0.1:+80", "aba_theme_app"),
            ("127.0.0.1:-1", "aba_theme_app"),
            ("127.0.0.1:80a", "aba_theme_app"),
            ("127.0.0.1:8329; x=1", "aba_theme_app"),
            ("127.0.0.1:08329", "aba_theme_app_8329"),
            (" 127.0.0.1:8329 ", "aba_theme_app_8329"),
            ("[::1:8080", "aba_theme_app"),
            ("::1]:8080", "aba_theme_app"),
            ("[::1]x:8080", "aba_theme_app"),
        ] {
            assert_eq!(own_cookie_name(host), name, "{host:?}");
        }
    }

    #[test]
    fn an_own_theme_wins_in_its_own_app_only() {
        let shared = ThemeChoice::NONE.with_scheme(Scheme::Light);
        let own = ThemeChoice::new(Scheme::Dark, Palette::Plum);
        let cookies = "a=1; aba_theme=scheme=light; aba_theme_app_8329=scheme=dark&palette=plum";
        for (host, want) in [
            ("127.0.0.1:8329", Some(own)),
            ("127.0.0.1:8330", None),
            ("127.0.0.1", None),
            ("", None),
        ] {
            let stored = StoredTheme::from_cookies(cookies, host);
            assert_eq!(stored.shared, Some(shared), "{host}");
            assert_eq!((stored.own, stored.is_own()), (want, want.is_some()));
            assert_eq!(stored.choice(), Some(want.unwrap_or(shared)), "{host}");
        }
        // The shared cookie is none of the own ones, and an old kit reads only the shared one.
        let only_own = "aba_theme_app=scheme=dark&palette=plum";
        assert_eq!(find_cookie(only_own), None);
        assert_eq!(choice_from_cookies(cookies), shared);
        let stored = StoredTheme::from_cookies(only_own, "app.abaserver.net");
        assert_eq!((stored.shared, stored.own), (None, Some(own)));
        assert_eq!(StoredTheme::from_cookies("", "x"), StoredTheme::default());
        assert_eq!(StoredTheme::default().choice(), None);
    }

    #[test]
    fn an_own_theme_is_read_leniently() {
        let read = |value: &str| {
            let cookies = format!("aba_theme=palette=ocean; aba_theme_app={value}");
            StoredTheme::from_cookies(&cookies, "app.abaserver.net")
        };
        // A newer kit's palette: the app's default shows for it, not the shared pick.
        let newer = read("scheme=dark&palette=neon&density=compact");
        assert_eq!(newer.own, Some(ThemeChoice::NONE.with_scheme(Scheme::Dark)));
        assert_eq!(
            newer.choice().unwrap().look(Palette::Ember),
            Look::new(Scheme::Dark, Palette::Ember)
        );
        // Nothing readable: no own theme.
        for junk in ["", "on", "scheme=neon", "&&"] {
            let stored = read(junk);
            assert!(!stored.is_own(), "{junk}");
            assert_eq!(
                stored.choice(),
                Some(ThemeChoice::NONE.with_palette(Palette::Ocean))
            );
        }
    }

    #[test]
    fn the_own_cookie_never_names_a_domain_and_holds_both_parts() {
        let look = Look::palette(Palette::Ember);
        for (host, secure, name, end) in [
            ("app.abaserver.net", true, "aba_theme_app", "; Secure"),
            ("127.0.0.1:8329", false, "aba_theme_app_8329", ""),
        ] {
            assert_eq!(
                own_cookie_header(Some(look), host, secure),
                format!(
                    "{name}=scheme=system&palette=ember; Path=/; Max-Age=31536000; SameSite=Lax{end}"
                )
            );
            assert_eq!(
                own_cookie_header(None, host, secure),
                format!("{name}=; Path=/; Max-Age=0; SameSite=Lax{end}")
            );
        }
        // Nor does a shared write touch it.
        let shared = set_cookie_headers(ThemeChoice::from(look), "app.abaserver.net", true);
        assert!(shared.iter().all(|line| !line.contains(OWN_COOKIE_NAME)));
    }

    #[test]
    fn the_03_word_becomes_a_scheme_choice() {
        assert_eq!(
            legacy_choice("dark"),
            Some(ThemeChoice::NONE.with_scheme(Scheme::Dark))
        );
        assert_eq!(
            legacy_choice(" system "),
            Some(ThemeChoice::NONE.with_scheme(Scheme::System))
        );
        assert_eq!(legacy_choice("blossom"), None);
        assert_eq!(legacy_choice(""), None);
    }

    #[test]
    fn a_pill_radius_on_a_rule_that_can_wrap_is_found() {
        let css = "/* .x { border-radius: 999px; } */\n.chip,\n.badge {\n  border-radius: 999px;\n}\n\
                   @media (min-width: 1px) { .big { border-radius: 9999px; padding: 0 } }\n\
                   .one { border-radius: 999px; white-space: nowrap; }\n\
                   .track { border-radius: 999px; }\n\
                   .ok { border-radius: var(--pill-radius); }\n.round { border-radius: 50%; }";
        assert_eq!(
            wrapping_pill_rules(css, &[".track"]),
            [".chip, .badge", ".big"]
        );
        assert!(wrapping_pill_rules("", &[]).is_empty());
    }
}

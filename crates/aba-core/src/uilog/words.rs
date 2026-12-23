//! The words of the log: enums whose variants are written as one fixed word, the name a developer
//! gives a control, a route and a session. None of them can hold a text of a page: an enum is one of
//! its words, and [`Word`], [`Route`] and [`Session`] are short checked bytes in place.

/// Enums whose variants are the words of the log.
macro_rules! words {
    ($($(#[$doc:meta])* $name:ident { $($variant:ident = $word:literal),+ $(,)? })+) => {$(
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $name { $($variant),+ }
        impl $name {
            /// Every one of them.
            pub const ALL: &'static [$name] = &[$($name::$variant),+];
            /// The word the log writes.
            pub const fn word(self) -> &'static str {
                match self { $($name::$variant => $word),+ }
            }
            /// The way back from [`word`](Self::word); `None` for any other text.
            pub fn parse(word: &str) -> Option<$name> {
                $name::ALL.iter().copied().find(|one| one.word() == word)
            }
        }
    )+};
}
pub(crate) use words;

words! {
    /// How much an app lets be recorded. `NoKeys` is strict, and nothing from the keyboard.
    Level { Full = "full", Strict = "strict", NoKeys = "nokeys" }
    /// What the device's readable cookie says: it records and started by itself, it records after a press, it is switched off.
    Mark { Itself = "itself", Pressed = "on", Off = "off" }
    /// What was shown.
    Note {
        Error = "error", Refusal = "refusal", Warning = "warning", Question = "question",
        Offline = "offline", Info = "info",
    }
    /// What the person waited for.
    Wait { Page = "page", Button = "button" }
}

/// A name a developer gives a control: a literal, checked while compiling (`a-z`, `0-9`, `-`, 1 to 24 characters).
///
/// ```
/// use aba_core::ui_name;
/// assert_eq!(ui_name!("save-week").mark(), "save-week.c9f0");
/// let _ = aba_core::ui_name!("by-its-path");
/// ```
///
/// A variable, a text made by the program, a capital, an empty name and a long one do not compile:
///
/// ```compile_fail
/// let name = "save-week";
/// let _ = aba_core::ui_name!(name);
/// ```
///
/// ```compile_fail
/// let _ = aba_core::ui_name!(String::from("save").as_str());
/// ```
///
/// ```compile_fail
/// let _ = aba_core::ui_name!("Save");
/// ```
///
/// ```compile_fail
/// let _ = aba_core::ui_name!("");
/// ```
///
/// ```compile_fail
/// let _ = aba_core::ui_name!("abcdefghijklmnopqrstuvwxy");
/// ```
#[macro_export]
macro_rules! ui_name {
    ($name:literal) => {{
        const NAME: $crate::uilog::UiName = $crate::uilog::UiName::literal($name);
        NAME
    }};
}

/// Made by [`ui_name!`](crate::ui_name) only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiName(&'static str);

impl UiName {
    #[doc(hidden)]
    pub const fn literal(name: &'static str) -> UiName {
        let bytes = name.as_bytes();
        assert!(
            !bytes.is_empty() && bytes.len() <= 24,
            "a ui name has 1 to 24 characters"
        );
        let mut i = 0;
        while i < bytes.len() {
            assert!(
                matches!(bytes[i], b'a'..=b'z' | b'0'..=b'9' | b'-'),
                "a ui name holds a-z, 0-9 and - only"
            );
            i += 1;
        }
        UiName(name)
    }

    pub const fn as_str(self) -> &'static str {
        self.0
    }

    /// What stands in the page as `data-ui`: the name, a dot and its check, `save-week.c9f0`.
    pub fn mark(self) -> String {
        format!("{}.{:04x}", self.0, check(self.0.as_bytes()))
    }
}

/// The check of a name. It is no secret: it tells `ui_name!` from an attribute somebody wrote by hand.
fn check(name: &[u8]) -> u32 {
    name.iter()
        .fold(7, |sum, byte| (sum * 31 + u32::from(*byte)) % 65_521)
}

/// A name as the log holds it: at most 24 checked characters, stored in place.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Word {
    len: u8,
    bytes: [u8; 24],
}

impl Word {
    /// From a `data-ui` attribute; `None` when its check is missing or wrong.
    pub fn from_mark(mark: &str) -> Option<Word> {
        let (name, sum) = mark.rsplit_once('.')?;
        let word = Word::new(name)?;
        (sum == format!("{:04x}", check(name.as_bytes()))).then_some(word)
    }

    /// The name of a line that was read; not for a page, which must show the check.
    pub(crate) fn new(name: &str) -> Option<Word> {
        let plain = !name.is_empty()
            && name.len() <= 24
            && name
                .bytes()
                .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'));
        if !plain {
            return None;
        }
        let mut bytes = [0; 24];
        bytes[..name.len()].copy_from_slice(name.as_bytes());
        Some(Word {
            len: name.len() as u8,
            bytes,
        })
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..usize::from(self.len)]).unwrap_or_default()
    }
}

impl std::fmt::Debug for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Word({})", self.as_str())
    }
}

/// A page's route: `/recipes/:`. At most 64 characters of `a-z`, `0-9`, `/`, `:` and `-`, stored in place.
/// A segment is `:` or a fixed word of at most 32 characters that is not a number: an id has no place.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Route {
    len: u8,
    bytes: [u8; 64],
}

/// The longest segment a route keeps.
const SEGMENT: usize = 32;
/// The longest route.
const ROUTE: usize = 64;

/// Whether a segment can stand in a route as it is (`:` is not a fixed word).
fn is_fixed(segment: &str) -> bool {
    !segment.is_empty()
        && segment.len() <= SEGMENT
        && segment
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'))
        && !segment.bytes().all(|b| b.is_ascii_digit())
}

/// A route being put together, segment by segment; what no longer fits is left out.
struct RouteBuild {
    len: usize,
    bytes: [u8; ROUTE],
    full: bool,
}

impl RouteBuild {
    fn new() -> RouteBuild {
        RouteBuild {
            len: 0,
            bytes: [0; ROUTE],
            full: false,
        }
    }

    fn push(&mut self, segment: &str) {
        if self.full || self.len + 1 + segment.len() > ROUTE {
            self.full = true;
            return;
        }
        self.bytes[self.len] = b'/';
        self.bytes[self.len + 1..self.len + 1 + segment.len()].copy_from_slice(segment.as_bytes());
        self.len += 1 + segment.len();
    }

    fn done(mut self) -> Route {
        if self.len == 0 {
            self.bytes[0] = b'/';
            self.len = 1;
        }
        Route {
            len: self.len as u8,
            bytes: self.bytes,
        }
    }
}

impl Route {
    /// The route `/`.
    pub fn root() -> Route {
        RouteBuild::new().done()
    }

    /// From axum's `MatchedPath` (`/recipes/{id}`): a segment in braces, one with another character, one of digits only
    /// and one above 32 characters each become `:`. Segments past 64 characters are left out.
    pub fn from_matched(pattern: &str) -> Route {
        let mut build = RouteBuild::new();
        for segment in pattern.split('/').filter(|s| !s.is_empty()) {
            build.push(if is_fixed(segment) { segment } else { ":" });
        }
        build.done()
    }

    /// A page of an app without patterns: `nav2` for the second entry of the navigation, `nav2/:` below it, `nav0`
    /// for a page under no entry.
    pub fn unnamed(entry: u8, below: bool) -> Route {
        let text = format!("nav{entry}{}", if below { "/:" } else { "" });
        let mut bytes = [0; ROUTE];
        bytes[..text.len()].copy_from_slice(text.as_bytes());
        Route {
            len: text.len() as u8,
            bytes,
        }
    }

    /// A route as it is written; `None` for any other text.
    pub fn parse(text: &str) -> Option<Route> {
        if let Some(rest) = text.strip_prefix("nav") {
            let (number, below) = match rest.strip_suffix("/:") {
                Some(number) => (number, true),
                None => (rest, false),
            };
            let route = Route::unnamed(number.parse().ok()?, below);
            return (route.as_str() == text).then_some(route);
        }
        let rest = text.strip_prefix('/')?;
        if text.len() > ROUTE {
            return None;
        }
        if !rest.is_empty() && !rest.split('/').all(|s| s == ":" || is_fixed(s)) {
            return None;
        }
        let mut bytes = [0; ROUTE];
        bytes[..text.len()].copy_from_slice(text.as_bytes());
        Some(Route {
            len: text.len() as u8,
            bytes,
        })
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..usize::from(self.len)]).unwrap_or_default()
    }
}

impl std::fmt::Debug for Route {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Route({})", self.as_str())
    }
}

/// The route patterns of a browser app, checked while compiling when it is a `const`:
/// `UiRoutes::new(&["/", "/recipes/:id"])`.
///
/// ```compile_fail
/// const BAD: aba_core::uilog::UiRoutes = aba_core::uilog::UiRoutes::new(&["/Recipes"]);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiRoutes(&'static [&'static str]);

impl UiRoutes {
    /// Panics on a pattern that does not start with `/` or holds another character than [`Route`] allows.
    pub const fn new(patterns: &'static [&'static str]) -> UiRoutes {
        let mut p = 0;
        while p < patterns.len() {
            let bytes = patterns[p].as_bytes();
            assert!(
                !bytes.is_empty() && bytes[0] == b'/',
                "a route pattern starts with /"
            );
            let mut i = 0;
            while i < bytes.len() {
                assert!(
                    matches!(bytes[i], b'a'..=b'z' | b'0'..=b'9' | b'/' | b':' | b'-'),
                    "a route pattern holds a-z, 0-9, /, : and - only"
                );
                i += 1;
            }
            p += 1;
        }
        UiRoutes(patterns)
    }

    /// The pattern `path` belongs to, its named parts as `:`. The one with more fixed segments wins. `None` without a match.
    pub fn find(self, path: &str) -> Option<Route> {
        let path = path.split(['?', '#']).next().unwrap_or_default();
        let parts = || path.split('/').filter(|s| !s.is_empty());
        let mut best: Option<(usize, &str)> = None;
        for pattern in self.0 {
            let wanted = || pattern.split('/').filter(|s| !s.is_empty());
            if wanted().count() != parts().count() {
                continue;
            }
            if !wanted()
                .zip(parts())
                .all(|(w, p)| w.contains(':') || w == p)
            {
                continue;
            }
            let fixed = wanted().filter(|w| !w.contains(':')).count();
            if best.is_none_or(|(most, _)| fixed > most) {
                best = Some((fixed, pattern));
            }
        }
        best.map(|(_, pattern)| Route::from_matched(pattern))
    }
}

/// Six random characters of `a-z0-9`: one stay of a page (a browser app) or of a tab (server pages).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Session([u8; 6]);

const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";

impl Session {
    /// From any random number.
    pub fn from_random(random: u64) -> Session {
        let mut rest = random;
        let mut bytes = [b'0'; 6];
        for byte in &mut bytes {
            *byte = DIGITS[(rest % 36) as usize];
            rest /= 36;
        }
        Session(bytes)
    }

    pub fn parse(text: &str) -> Option<Session> {
        let bytes: [u8; 6] = text.as_bytes().try_into().ok()?;
        bytes
            .iter()
            .all(|b| DIGITS.contains(b))
            .then_some(Session(bytes))
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.0).unwrap_or_default()
    }
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Session({})", self.as_str())
    }
}

/// The short sign of a device in a stored line, four hex digits. The receiver writes it; a page cannot know it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Device(pub u16);

impl Device {
    /// The sign of a device id, by the same check as a name's (for a receiver that keeps no list
    /// of devices).
    pub fn from_id(id: &str) -> Device {
        Device(check(id.as_bytes()) as u16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_and_its_check() {
        let name = crate::ui_name!("save-week");
        assert_eq!(name.mark(), "save-week.c9f0");
        assert_eq!(name.as_str(), "save-week");
        let word = Word::from_mark("save-week.c9f0").expect("a word");
        assert_eq!(word.as_str(), "save-week");
        for wrong in [
            "save-week",
            "save-week.",
            "save-week.c9f1",
            "save-week.C9F0",
            "save-weeks.c9f0",
            ".0007",
            "Save.0000",
            "abcdefghijklmnopqrstuvwxy.0000",
            "save week.c9f0",
        ] {
            assert_eq!(Word::from_mark(wrong), None, "{wrong}");
        }
        assert_eq!(
            Word::from_mark(&crate::ui_name!("abcdefghijklmnopqrstuvwx").mark())
                .map(|w| w.as_str().len()),
            Some(24)
        );
    }

    #[test]
    fn a_route_from_a_matched_path_holds_no_id() {
        for (pattern, route) in [
            ("/", "/"),
            ("", "/"),
            ("/week", "/week"),
            ("/week/", "/week"),
            ("/recipes/{id}", "/recipes/:"),
            ("/files/{*rest}", "/files/:"),
            ("/recipes/123", "/recipes/:"),
            ("/a_b/Cd/e.f/a:b", "/:/:/:/:"),
            ("/2024x/x-1", "/2024x/x-1"),
            ("/abcdefghijklmnopqrstuvwxyzabcdefg", "/:"),
            (
                "/abcdefghijklmnopqrstuvwxyzabcdef",
                "/abcdefghijklmnopqrstuvwxyzabcdef",
            ),
        ] {
            assert_eq!(Route::from_matched(pattern).as_str(), route, "{pattern}");
        }
        let long = Route::from_matched(&"/abcdefghij".repeat(9));
        assert_eq!(long.as_str(), "/abcdefghij".repeat(5));
        assert!(long.as_str().len() <= 64);
        assert_eq!(Route::parse(long.as_str()), Some(long));
    }

    #[test]
    fn a_route_is_parsed_only_as_it_is_written() {
        for good in [
            "/",
            "/week",
            "/recipes/:",
            "/:/x",
            "nav0",
            "nav2/:",
            "nav255",
        ] {
            assert_eq!(
                Route::parse(good).map(|r| r.as_str().to_string()),
                Some(good.into())
            );
        }
        for bad in [
            "",
            "week",
            "//",
            "/week/",
            "/Week",
            "/w\u{e4}ek",
            "/12",
            "/a b",
            "/a:b",
            "nav",
            "nav02",
            "nav256",
            "nav2/x",
        ] {
            assert_eq!(Route::parse(bad), None, "{bad}");
        }
        assert!(Route::parse(&format!("/{}", "a".repeat(32))).is_some());
        assert_eq!(Route::parse(&format!("/{}", "a".repeat(33))), None);
        let sixty_five = format!("/{}/{}/x", "a".repeat(31), "b".repeat(30));
        assert_eq!(sixty_five.len(), 65);
        assert_eq!(Route::parse(&sixty_five), None);
        assert_eq!(Route::unnamed(3, true).as_str(), "nav3/:");
        assert_eq!(Route::unnamed(0, false).as_str(), "nav0");
    }

    #[test]
    fn the_patterns_of_an_app() {
        const ROUTES: UiRoutes = UiRoutes::new(&[
            "/",
            "/recipes/:id",
            "/recipes/new",
            "/recipes/:id/step/:n",
            "/:page",
        ]);
        let found = |path: &str| ROUTES.find(path).map(|r| r.as_str().to_string());
        assert_eq!(found("/"), Some("/".into()));
        assert_eq!(found("/recipes/12"), Some("/recipes/:".into()));
        assert_eq!(found("/recipes/new"), Some("/recipes/new".into()));
        assert_eq!(
            found("/recipes/12/step/3"),
            Some("/recipes/:/step/:".into())
        );
        assert_eq!(found("/week?from=2026"), Some("/:".into()));
        assert_eq!(found("/recipes/12/edit"), None);
    }

    #[test]
    fn a_session_is_six_of_a_to_z_and_digits() {
        for random in [0, 1, 35, 36, u64::MAX, 0x1234_5678_9abc_def0] {
            let session = Session::from_random(random);
            assert_eq!(session.as_str().len(), 6);
            assert_eq!(Session::parse(session.as_str()), Some(session));
        }
        assert_ne!(Session::from_random(1), Session::from_random(2));
        for bad in ["", "abcde", "abcdefg", "abcde-", "ABCDEF"] {
            assert_eq!(Session::parse(bad), None, "{bad}");
        }
    }
}

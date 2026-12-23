//! One line of the log and its one written form: a JSON object on one line, without spaces, the
//! fields in a fixed order, a field without a value left out. `t`, `s`, `n` and `e` first, then the
//! event's own fields, last `lost` (only above 0).
//!
//! | `e` | Fields in order (`?`: optional) |
//! |---|---|
//! | `start` | `d`? `b`? `kit` `win` `in` `as` `how` `lv` `ms`? |
//! | `go` | `p` `to` `how` `ms` `deep` `did` |
//! | `press` | `p` `at` `k` `v`? `i`? `u`? `x` `y` `deep` `by` `r` `lag`? `rep`? `ms`? `held`? `swipe`? |
//! | `miss` | `p` `at` `x` `y` `by` |
//! | `open` | `p` `at` `k` `u`? `from`? |
//! | `close` | `p` `at` `k` `how` `ms` `did` |
//! | `change` | `p` `at` `k` `u`? `to`? `of`? |
//! | `edit` | `p` `at` `k` `u`? `ms`? |
//! | `scroll` | `p` `in` `a` `b` `scr` `ms` `v` `turn` `stop` `end` `by` |
//! | `wait` | `p` `at` `k` `ms` |
//! | `note` | `p` `at` `k` |
//! | `fault` | `p` `k` |
//! | `keys` | `p` `tab` `arrow` `esc` `cut` `ms` |
//! | `clip` | `p` `at` `k` |
//! | `size` | `win` `k` |
//! | `away` | `p` `ms` |
//! | `end` | `p` `ms` `act` `press` |
//!
//! Limits: `t` 1600000000000 to 4102444800000, `n` 1 to 3001, `lost` 1 to 999999, `ms` 0 to
//! 86400000 (a wait from 300, an away from 5000), a percentage (`x`, `y`, `a`, `b`, the `deep` of a
//! `go`) 0 to 100, a count (`did`, `turn`, `stop`, `tab`, `arrow`, `esc`, `cut`, `press`) 0 to 999,
//! a decimal (`scr`, `v`, the `deep` of a `press`) 0 to 99.9 with at most one decimal, `lag` 201 to
//! 60000, `rep` 2 to 999 (`ms` only with it), `to` and `of` 1 to 999, a side of `win` 1 to 10000.
//! [`Line::read`] refuses anything else; the recorder cuts what is above its limit.

use super::place::{Kind, Place, Variant};
use super::words::{Device, Level, Note, Route, Session, Wait, Word, words};
use crate::Icon;

words! {
    /// What pressed.
    By { Touch = "touch", Mouse = "mouse", Pen = "pen", Key = "key" }
    /// What followed a press.
    Outcome {
        Go = "go", Open = "open", Close = "close", Change = "change", Busy = "busy", Off = "off",
        Nothing = "none", Live = "live",
    }
    /// How the window is used.
    Input { Touch = "touch", Mouse = "mouse" }
    /// Whether the page runs installed or in a tab.
    Mode { App = "app", Tab = "tab" }
    /// How the page was loaded.
    Load { Cold = "cold", Reload = "reload" }
    /// How a page was reached.
    GoHow { Tab = "tab", More = "more", Link = "link", Back = "back", Forward = "forward", Code = "code" }
    /// What opened or closed.
    LayerKind { Sheet = "sheet", Menu = "menu", Fold = "fold", More = "more", Viewer = "viewer" }
    /// How it closed.
    CloseHow {
        Action = "action", Button = "button", Outside = "outside", Escape = "escape",
        Back = "back", Code = "code",
    }
    /// The kind of a field that was changed.
    EditKind { Text = "text", Number = "number", Date = "date", File = "file" }
    /// What broke.
    FaultKind { Script = "script", Panic = "panic", File = "file" }
    /// What the clipboard saw.
    ClipKind { Copy = "copy", Paste = "paste" }
    /// Why the window changed its size.
    SizeKind { Turn = "turn", Window = "window", Keyboard = "keyboard", Zoom = "zoom" }
}

/// The version of the kit that wrote a session: three numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version(pub u16, pub u16, pub u16);

impl Version {
    /// The version of this kit.
    pub const KIT: Version = Version::of(env!("CARGO_PKG_VERSION"));

    /// The numbers of `a.b.c`; anything after a third number is left out.
    const fn of(text: &str) -> Version {
        let bytes = text.as_bytes();
        let mut parts = [0u16; 3];
        let mut part = 0;
        let mut i = 0;
        while i < bytes.len() {
            match bytes[i] {
                b'0'..=b'9' => parts[part] = parts[part] * 10 + (bytes[i] - b'0') as u16,
                b'.' if part < 2 => part += 1,
                _ => break,
            }
            i += 1;
        }
        Version(parts[0], parts[1], parts[2])
    }

    /// From `a.b.c`, each number 0 to 999.
    pub fn parse(text: &str) -> Option<Version> {
        let mut parts = text.split('.').map(|p| {
            let plain = !p.is_empty() && p.len() <= 3 && p.bytes().all(|b| b.is_ascii_digit());
            plain.then(|| p.parse::<u16>().ok()).flatten()
        });
        let version = Version(parts.next()??, parts.next()??, parts.next()??);
        parts.next().is_none().then_some(version)
    }

    fn write(self) -> String {
        format!("{}.{}.{}", self.0, self.1, self.2)
    }
}

/// What happened. Numbers that are decimals are held in tenths (`scr: 23` is 2.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    /// The first line of a session.
    Start {
        /// The receiver's short sign of the device; a page leaves it out.
        d: Option<Device>,
        /// The first eight hex digits of the app's build.
        b: Option<u32>,
        kit: Version,
        win: [u16; 2],
        input: Input,
        mode: Mode,
        how: Load,
        lv: Level,
        ms: Option<u32>,
    },
    /// A page change.
    Go {
        p: Route,
        to: Route,
        how: GoHow,
        ms: u32,
        deep: u8,
        did: u16,
    },
    /// A press on a control.
    Press {
        p: Route,
        at: Place,
        k: Kind,
        v: Option<Variant>,
        i: Option<Icon>,
        u: Option<Word>,
        x: u8,
        y: u8,
        /// Screens below the top, in tenths.
        deep: u16,
        by: By,
        r: Outcome,
        lag: Option<u32>,
        rep: Option<u16>,
        ms: Option<u32>,
        held: bool,
        swipe: bool,
    },
    /// A press that hit nothing pressable.
    Miss {
        p: Route,
        at: Place,
        x: u8,
        y: u8,
        by: By,
    },
    /// A sheet, menu, fold, More list or picture view opened.
    Open {
        p: Route,
        at: Place,
        k: LayerKind,
        u: Option<Word>,
        from: Option<Place>,
    },
    /// It closed.
    Close {
        p: Route,
        at: Place,
        k: LayerKind,
        how: CloseHow,
        ms: u32,
        did: u16,
    },
    /// A switch, choice, tab, slider or stepper.
    Change {
        p: Route,
        at: Place,
        k: Kind,
        u: Option<Word>,
        to: Option<u16>,
        of: Option<u16>,
    },
    /// A field was changed and left.
    Edit {
        p: Route,
        at: Place,
        k: EditKind,
        u: Option<Word>,
        ms: Option<u32>,
    },
    /// One run of scrolling in one place.
    Scroll {
        p: Route,
        /// Written as `in`.
        area: Place,
        a: u8,
        b: u8,
        /// Screens moved, in tenths.
        scr: u16,
        ms: u32,
        /// Screens per second at the fastest, in tenths.
        v: u16,
        turn: u16,
        stop: u16,
        end: bool,
        by: By,
    },
    /// Something the person waited for.
    Wait {
        p: Route,
        at: Place,
        k: Wait,
        ms: u32,
    },
    /// An error, a warning or another note was shown.
    Note { p: Route, at: Place, k: Note },
    /// Something broke.
    Fault { p: Route, k: FaultKind },
    /// Keys outside text fields, as counts.
    Keys {
        p: Route,
        tab: u16,
        arrow: u16,
        esc: u16,
        cut: u16,
        ms: u32,
    },
    /// Something was copied or pasted.
    Clip { p: Route, at: Place, k: ClipKind },
    /// The window has another size.
    Size { win: [u16; 2], k: SizeKind },
    /// The person left and came back.
    Away { p: Route, ms: u32 },
    /// The last line of a session.
    End {
        p: Route,
        ms: u32,
        act: u32,
        press: u16,
    },
}

/// One line of the log: when, in which session, its number there, and what happened.
#[derive(Clone, PartialEq)]
pub struct Line {
    t: u64,
    s: Session,
    n: u32,
    lost: u32,
    event: Event,
}

/// Why a line is not taken. It never repeats what was received.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// Not the written form: the shape, the length, a space, another order.
    Form,
    /// A field is missing, unknown, twice there or of another type.
    Field,
    /// A word, place, route or name that is none.
    Word,
    /// A number out of its range.
    Range,
}

/// The limits of the fields, shared with the recorder.
pub(crate) const T_MIN: u64 = 1_600_000_000_000;
pub(crate) const T_MAX: u64 = 4_102_444_800_000;
pub(crate) const N_MAX: u32 = 3_001;
pub(crate) const LOST_MAX: u32 = 999_999;
pub(crate) const MS_MAX: u32 = 86_400_000;
pub(crate) const COUNT_MAX: u16 = 999;
pub(crate) const TENTHS_MAX: u16 = 999;
pub(crate) const LAG_MIN: u32 = 201;
pub(crate) const LAG_MAX: u32 = 60_000;
pub(crate) const WAIT_MIN: u32 = 300;
pub(crate) const AWAY_MIN: u32 = 5_000;
pub(crate) const WIN_MAX: u16 = 10_000;
/// A longer line is refused before it is parsed.
const BYTES_MAX: usize = 512;

// --- writing -----------------------------------------------------------------

fn key(out: &mut String, name: &str) {
    out.push_str(",\"");
    out.push_str(name);
    out.push_str("\":");
}

fn number(out: &mut String, name: &str, value: impl Into<u64>) {
    key(out, name);
    out.push_str(&value.into().to_string());
}

fn optional(out: &mut String, name: &str, value: Option<impl Into<u64>>) {
    if let Some(value) = value {
        number(out, name, value);
    }
}

fn tenths(out: &mut String, name: &str, value: u16) {
    key(out, name);
    out.push_str(&(value / 10).to_string());
    if !value.is_multiple_of(10) {
        out.push('.');
        out.push_str(&(value % 10).to_string());
    }
}

/// A word of the log: it is checked bytes, so nothing in it needs an escape.
fn word(out: &mut String, name: &str, value: &str) {
    key(out, name);
    out.push('"');
    out.push_str(value);
    out.push('"');
}

fn page(out: &mut String, p: &Route) {
    word(out, "p", p.as_str());
}

fn pair(out: &mut String, name: &str, value: [u16; 2]) {
    key(out, name);
    out.push('[');
    out.push_str(&value[0].to_string());
    out.push(',');
    out.push_str(&value[1].to_string());
    out.push(']');
}

impl Event {
    /// The word of `e`.
    pub const fn name(&self) -> &'static str {
        match self {
            Event::Start { .. } => "start",
            Event::Go { .. } => "go",
            Event::Press { .. } => "press",
            Event::Miss { .. } => "miss",
            Event::Open { .. } => "open",
            Event::Close { .. } => "close",
            Event::Change { .. } => "change",
            Event::Edit { .. } => "edit",
            Event::Scroll { .. } => "scroll",
            Event::Wait { .. } => "wait",
            Event::Note { .. } => "note",
            Event::Fault { .. } => "fault",
            Event::Keys { .. } => "keys",
            Event::Clip { .. } => "clip",
            Event::Size { .. } => "size",
            Event::Away { .. } => "away",
            Event::End { .. } => "end",
        }
    }

    /// What `level` lets stay of it (see [`Line::for_level`]).
    pub(crate) fn for_level(mut self, level: Level) -> Option<Event> {
        if level == Level::Full {
            return Some(self);
        }
        let no_keys = level == Level::NoKeys;
        let by_key = |by: By| no_keys && by == By::Key;
        match &mut self {
            Event::Press { at, by, r, .. } => {
                if by_key(*by) {
                    return None;
                }
                *at = at.strict();
                if no_keys && *r == Outcome::Live {
                    *r = Outcome::Change;
                }
            }
            Event::Miss { at, by, .. } => {
                if by_key(*by) {
                    return None;
                }
                *at = at.without_end().strict();
            }
            Event::Open { at, from, .. } => {
                *at = at.strict();
                *from = from.map(Place::strict);
            }
            Event::Close { at, how, .. } => {
                if no_keys && *how == CloseHow::Escape {
                    return None;
                }
                *at = at.strict();
            }
            Event::Change { at, to, .. } => {
                *at = at.strict();
                *to = None;
            }
            Event::Edit { at, ms, .. } => {
                if no_keys {
                    return None;
                }
                *at = at.strict();
                *ms = None;
            }
            Event::Scroll { area, by, .. } => {
                if by_key(*by) {
                    return None;
                }
                *area = area.strict();
            }
            Event::Wait { at, .. } | Event::Note { at, .. } => *at = at.strict(),
            Event::Keys { .. } => {
                if no_keys {
                    return None;
                }
            }
            Event::Clip { .. } => return None,
            Event::Size { k, .. } => {
                if no_keys && *k == SizeKind::Keyboard {
                    return None;
                }
            }
            // The stored line must not claim more than what was kept of its session.
            Event::Start { lv, .. } => *lv = (*lv).max(level),
            Event::Go { .. } | Event::Fault { .. } | Event::Away { .. } | Event::End { .. } => {}
        }
        Some(self)
    }

    fn write(&self, out: &mut String) {
        match self {
            Event::Start {
                d,
                b,
                kit,
                win,
                input,
                mode,
                how,
                lv,
                ms,
            } => {
                if let Some(d) = d {
                    word(out, "d", &format!("{:04x}", d.0));
                }
                if let Some(b) = b {
                    word(out, "b", &format!("{b:08x}"));
                }
                word(out, "kit", &kit.write());
                pair(out, "win", *win);
                word(out, "in", input.word());
                word(out, "as", mode.word());
                word(out, "how", how.word());
                word(out, "lv", lv.word());
                optional(out, "ms", *ms);
            }
            Event::Go {
                p,
                to,
                how,
                ms,
                deep,
                did,
            } => {
                page(out, p);
                word(out, "to", to.as_str());
                word(out, "how", how.word());
                number(out, "ms", *ms);
                number(out, "deep", *deep);
                number(out, "did", *did);
            }
            Event::Press {
                p,
                at,
                k,
                v,
                i,
                u,
                x,
                y,
                deep,
                by,
                r,
                lag,
                rep,
                ms,
                held,
                swipe,
            } => {
                page(out, p);
                word(out, "at", &at.write());
                word(out, "k", k.word());
                if let Some(v) = v {
                    word(out, "v", v.word());
                }
                if let Some(i) = i {
                    word(out, "i", i.name());
                }
                if let Some(u) = u {
                    word(out, "u", u.as_str());
                }
                number(out, "x", *x);
                number(out, "y", *y);
                tenths(out, "deep", *deep);
                word(out, "by", by.word());
                word(out, "r", r.word());
                optional(out, "lag", *lag);
                optional(out, "rep", *rep);
                optional(out, "ms", *ms);
                if *held {
                    number(out, "held", 1u8);
                }
                if *swipe {
                    number(out, "swipe", 1u8);
                }
            }
            Event::Miss { p, at, x, y, by } => {
                page(out, p);
                word(out, "at", &at.write());
                number(out, "x", *x);
                number(out, "y", *y);
                word(out, "by", by.word());
            }
            Event::Open { p, at, k, u, from } => {
                page(out, p);
                word(out, "at", &at.write());
                word(out, "k", k.word());
                if let Some(u) = u {
                    word(out, "u", u.as_str());
                }
                if let Some(from) = from {
                    word(out, "from", &from.write());
                }
            }
            Event::Close {
                p,
                at,
                k,
                how,
                ms,
                did,
            } => {
                page(out, p);
                word(out, "at", &at.write());
                word(out, "k", k.word());
                word(out, "how", how.word());
                number(out, "ms", *ms);
                number(out, "did", *did);
            }
            Event::Change {
                p,
                at,
                k,
                u,
                to,
                of,
            } => {
                page(out, p);
                word(out, "at", &at.write());
                word(out, "k", k.word());
                if let Some(u) = u {
                    word(out, "u", u.as_str());
                }
                optional(out, "to", *to);
                optional(out, "of", *of);
            }
            Event::Edit { p, at, k, u, ms } => {
                page(out, p);
                word(out, "at", &at.write());
                word(out, "k", k.word());
                if let Some(u) = u {
                    word(out, "u", u.as_str());
                }
                optional(out, "ms", *ms);
            }
            Event::Scroll {
                p,
                area,
                a,
                b,
                scr,
                ms,
                v,
                turn,
                stop,
                end,
                by,
            } => {
                page(out, p);
                word(out, "in", &area.write());
                number(out, "a", *a);
                number(out, "b", *b);
                tenths(out, "scr", *scr);
                number(out, "ms", *ms);
                tenths(out, "v", *v);
                number(out, "turn", *turn);
                number(out, "stop", *stop);
                number(out, "end", u8::from(*end));
                word(out, "by", by.word());
            }
            Event::Wait { p, at, k, ms } => {
                page(out, p);
                word(out, "at", &at.write());
                word(out, "k", k.word());
                number(out, "ms", *ms);
            }
            Event::Note { p, at, k } => {
                page(out, p);
                word(out, "at", &at.write());
                word(out, "k", k.word());
            }
            Event::Fault { p, k } => {
                page(out, p);
                word(out, "k", k.word());
            }
            Event::Keys {
                p,
                tab,
                arrow,
                esc,
                cut,
                ms,
            } => {
                page(out, p);
                number(out, "tab", *tab);
                number(out, "arrow", *arrow);
                number(out, "esc", *esc);
                number(out, "cut", *cut);
                number(out, "ms", *ms);
            }
            Event::Clip { p, at, k } => {
                page(out, p);
                word(out, "at", &at.write());
                word(out, "k", k.word());
            }
            Event::Size { win, k } => {
                pair(out, "win", *win);
                word(out, "k", k.word());
            }
            Event::Away { p, ms } => {
                page(out, p);
                number(out, "ms", *ms);
            }
            Event::End { p, ms, act, press } => {
                page(out, p);
                number(out, "ms", *ms);
                number(out, "act", *act);
                number(out, "press", *press);
            }
        }
    }
}

// --- reading -----------------------------------------------------------------

/// A value of the object; a string as the bounds of what stands between its quotes.
#[derive(Clone, Copy)]
enum Value {
    Whole(u64),
    Tenths(u64),
    Quoted(usize, usize),
    Pair(u64, u64),
}

/// The members of a line: the bounds of each key, its value, and whether a field took it.
struct Members(Vec<(usize, usize, Value, bool)>);

/// A walk over the bytes of a line.
struct Walk<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Walk<'_> {
    fn take(&mut self, byte: u8) -> bool {
        let found = self.bytes.get(self.at) == Some(&byte);
        if found {
            self.at += 1;
        }
        found
    }

    /// A string without escapes or control characters: the bounds of its inside.
    fn quoted(&mut self) -> Option<(usize, usize)> {
        if !self.take(b'"') {
            return None;
        }
        let from = self.at;
        loop {
            match *self.bytes.get(self.at)? {
                b'"' => break,
                b'\\' | 0..=0x1f => return None,
                _ => self.at += 1,
            }
        }
        self.at += 1;
        Some((from, self.at - 1))
    }

    fn whole(&mut self) -> Option<u64> {
        let from = self.at;
        let mut value: u64 = 0;
        while let Some(digit @ b'0'..=b'9') = self.bytes.get(self.at) {
            value = value
                .checked_mul(10)?
                .checked_add(u64::from(digit - b'0'))?;
            self.at += 1;
        }
        (self.at > from).then_some(value)
    }

    fn value(&mut self) -> Option<Value> {
        match self.bytes.get(self.at)? {
            b'"' => {
                let (from, to) = self.quoted()?;
                Some(Value::Quoted(from, to))
            }
            b'[' => {
                self.at += 1;
                let first = self.whole()?;
                if !self.take(b',') {
                    return None;
                }
                let second = self.whole()?;
                self.take(b']').then_some(Value::Pair(first, second))
            }
            _ => {
                let whole = self.whole()?;
                if !self.take(b'.') {
                    return Some(Value::Whole(whole));
                }
                let digit = *self.bytes.get(self.at)?;
                if !digit.is_ascii_digit() {
                    return None;
                }
                self.at += 1;
                Some(Value::Tenths(
                    whole
                        .checked_mul(10)?
                        .checked_add(u64::from(digit - b'0'))?,
                ))
            }
        }
    }
}

impl Members {
    fn of(text: &str) -> Option<Members> {
        let mut walk = Walk {
            bytes: text.as_bytes(),
            at: 0,
        };
        let mut members = Vec::new();
        if !walk.take(b'{') {
            return None;
        }
        loop {
            let (from, to) = walk.quoted()?;
            if !walk.take(b':') {
                return None;
            }
            members.push((from, to, walk.value()?, false));
            if walk.take(b'}') {
                break;
            }
            if !walk.take(b',') {
                return None;
            }
        }
        (walk.at == walk.bytes.len()).then_some(Members(members))
    }

    fn take(&mut self, bytes: &[u8], name: &str) -> Option<Value> {
        let member = self.0.iter_mut().find(|(from, to, _, taken)| {
            !taken && bytes.get(*from..*to) == Some(name.as_bytes())
        })?;
        member.3 = true;
        Some(member.2)
    }

    fn all_taken(&self) -> bool {
        self.0.iter().all(|member| member.3)
    }
}

/// The fields of a line that is being read.
struct Fields<'a> {
    bytes: &'a [u8],
    members: Members,
}

impl<'a> Fields<'a> {
    fn range(value: u64, low: u64, high: u64) -> Result<u64, Refused> {
        (low..=high)
            .contains(&value)
            .then_some(value)
            .ok_or(Refused::Range)
    }

    fn opt_number(&mut self, name: &str, low: u64, high: u64) -> Result<Option<u64>, Refused> {
        match self.members.take(self.bytes, name) {
            None => Ok(None),
            Some(Value::Whole(value)) => Self::range(value, low, high).map(Some),
            Some(_) => Err(Refused::Field),
        }
    }

    fn number(&mut self, name: &str, low: u64, high: u64) -> Result<u64, Refused> {
        self.opt_number(name, low, high)?.ok_or(Refused::Field)
    }

    fn ms(&mut self, low: u32) -> Result<u32, Refused> {
        Ok(self.number("ms", low.into(), MS_MAX.into())? as u32)
    }

    fn opt_ms(&mut self) -> Result<Option<u32>, Refused> {
        Ok(self.opt_number("ms", 0, MS_MAX.into())?.map(|ms| ms as u32))
    }

    fn percent(&mut self, name: &str) -> Result<u8, Refused> {
        Ok(self.number(name, 0, 100)? as u8)
    }

    fn count(&mut self, name: &str) -> Result<u16, Refused> {
        Ok(self.number(name, 0, COUNT_MAX.into())? as u16)
    }

    fn opt_position(&mut self, name: &str) -> Result<Option<u16>, Refused> {
        Ok(self
            .opt_number(name, 1, COUNT_MAX.into())?
            .map(|n| n as u16))
    }

    fn flag(&mut self, name: &str) -> Result<bool, Refused> {
        Ok(self.opt_number(name, 1, 1)?.is_some())
    }

    fn tenths(&mut self, name: &str) -> Result<u16, Refused> {
        let value = match self.members.take(self.bytes, name) {
            None => return Err(Refused::Field),
            Some(Value::Whole(value)) => value.checked_mul(10).ok_or(Refused::Range)?,
            Some(Value::Tenths(value)) => value,
            Some(_) => return Err(Refused::Field),
        };
        Ok(Self::range(value, 0, TENTHS_MAX.into())? as u16)
    }

    fn pair(&mut self) -> Result<[u16; 2], Refused> {
        match self.members.take(self.bytes, "win") {
            Some(Value::Pair(w, h)) => {
                let side = |v| Self::range(v, 1, WIN_MAX.into()).map(|v| v as u16);
                Ok([side(w)?, side(h)?])
            }
            _ => Err(Refused::Field),
        }
    }

    fn opt_quoted(&mut self, name: &str) -> Result<Option<&'a str>, Refused> {
        match self.members.take(self.bytes, name) {
            None => Ok(None),
            Some(Value::Quoted(from, to)) => {
                let inside = self
                    .bytes
                    .get(from..to)
                    .and_then(|b| std::str::from_utf8(b).ok());
                inside.map(Some).ok_or(Refused::Form)
            }
            Some(_) => Err(Refused::Field),
        }
    }

    fn opt_word<T>(
        &mut self,
        name: &str,
        parse: impl FnOnce(&str) -> Option<T>,
    ) -> Result<Option<T>, Refused> {
        self.opt_quoted(name)?
            .map(|text| parse(text).ok_or(Refused::Word))
            .transpose()
    }

    fn word<T>(&mut self, name: &str, parse: impl FnOnce(&str) -> Option<T>) -> Result<T, Refused> {
        self.opt_word(name, parse)?.ok_or(Refused::Field)
    }

    fn route(&mut self, name: &str) -> Result<Route, Refused> {
        self.word(name, Route::parse)
    }

    /// A place that may end in a control, never in what lay there.
    fn place(&mut self, name: &str) -> Result<Place, Refused> {
        self.word(name, |text| Place::parse(text).filter(|at| !at.has_lay()))
    }

    fn name(&mut self) -> Result<Option<Word>, Refused> {
        self.opt_word("u", Word::new)
    }

    fn event(&mut self, event: &str) -> Result<Event, Refused> {
        Ok(match event {
            "start" => Event::Start {
                d: self.opt_word("d", |t| hex(t, 4).map(|d| Device(d as u16)))?,
                b: self.opt_word("b", |t| hex(t, 8))?,
                kit: self.word("kit", Version::parse)?,
                win: self.pair()?,
                input: self.word("in", Input::parse)?,
                mode: self.word("as", Mode::parse)?,
                how: self.word("how", Load::parse)?,
                lv: self.word("lv", Level::parse)?,
                ms: self.opt_ms()?,
            },
            "go" => Event::Go {
                p: self.route("p")?,
                to: self.route("to")?,
                how: self.word("how", GoHow::parse)?,
                ms: self.ms(0)?,
                deep: self.percent("deep")?,
                did: self.count("did")?,
            },
            "press" => {
                let event = Event::Press {
                    p: self.route("p")?,
                    at: self.place("at")?,
                    k: self.word("k", Kind::parse)?,
                    v: self.opt_word("v", Variant::parse)?,
                    i: self.opt_word("i", Icon::parse_name)?,
                    u: self.name()?,
                    x: self.percent("x")?,
                    y: self.percent("y")?,
                    deep: self.tenths("deep")?,
                    by: self.word("by", By::parse)?,
                    r: self.word("r", Outcome::parse)?,
                    lag: self
                        .opt_number("lag", LAG_MIN.into(), LAG_MAX.into())?
                        .map(|v| v as u32),
                    rep: self
                        .opt_number("rep", 2, COUNT_MAX.into())?
                        .map(|v| v as u16),
                    ms: self.opt_ms()?,
                    held: self.flag("held")?,
                    swipe: self.flag("swipe")?,
                };
                if let Event::Press {
                    rep: None,
                    ms: Some(_),
                    ..
                } = event
                {
                    return Err(Refused::Field);
                }
                event
            }
            "miss" => Event::Miss {
                p: self.route("p")?,
                at: self.word("at", |t| Place::parse(t).filter(|at| !at.has_control()))?,
                x: self.percent("x")?,
                y: self.percent("y")?,
                by: self.word("by", By::parse)?,
            },
            "open" => Event::Open {
                p: self.route("p")?,
                at: self.place("at")?,
                k: self.word("k", LayerKind::parse)?,
                u: self.name()?,
                from: self.opt_word("from", |t| Place::parse(t).filter(|at| !at.has_lay()))?,
            },
            "close" => Event::Close {
                p: self.route("p")?,
                at: self.place("at")?,
                k: self.word("k", LayerKind::parse)?,
                how: self.word("how", CloseHow::parse)?,
                ms: self.ms(0)?,
                did: self.count("did")?,
            },
            "change" => Event::Change {
                p: self.route("p")?,
                at: self.place("at")?,
                k: self.word("k", Kind::parse)?,
                u: self.name()?,
                to: self.opt_position("to")?,
                of: self.opt_position("of")?,
            },
            "edit" => Event::Edit {
                p: self.route("p")?,
                at: self.place("at")?,
                k: self.word("k", EditKind::parse)?,
                u: self.name()?,
                ms: self.opt_ms()?,
            },
            "scroll" => Event::Scroll {
                p: self.route("p")?,
                area: self.place("in")?,
                a: self.percent("a")?,
                b: self.percent("b")?,
                scr: self.tenths("scr")?,
                ms: self.ms(0)?,
                v: self.tenths("v")?,
                turn: self.count("turn")?,
                stop: self.count("stop")?,
                end: self.number("end", 0, 1)? == 1,
                by: self.word("by", By::parse)?,
            },
            "wait" => Event::Wait {
                p: self.route("p")?,
                at: self.place("at")?,
                k: self.word("k", Wait::parse)?,
                ms: self.ms(WAIT_MIN)?,
            },
            "note" => Event::Note {
                p: self.route("p")?,
                at: self.place("at")?,
                k: self.word("k", Note::parse)?,
            },
            "fault" => Event::Fault {
                p: self.route("p")?,
                k: self.word("k", FaultKind::parse)?,
            },
            "keys" => Event::Keys {
                p: self.route("p")?,
                tab: self.count("tab")?,
                arrow: self.count("arrow")?,
                esc: self.count("esc")?,
                cut: self.count("cut")?,
                ms: self.ms(0)?,
            },
            "clip" => Event::Clip {
                p: self.route("p")?,
                at: self.place("at")?,
                k: self.word("k", ClipKind::parse)?,
            },
            "size" => Event::Size {
                win: self.pair()?,
                k: self.word("k", SizeKind::parse)?,
            },
            "away" => Event::Away {
                p: self.route("p")?,
                ms: self.ms(AWAY_MIN)?,
            },
            "end" => Event::End {
                p: self.route("p")?,
                ms: self.ms(0)?,
                act: self.number("act", 0, MS_MAX.into())? as u32,
                press: self.count("press")?,
            },
            _ => return Err(Refused::Word),
        })
    }
}

/// Exactly `digits` hex digits in lower case.
fn hex(text: &str, digits: usize) -> Option<u32> {
    let plain =
        text.len() == digits && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    plain.then(|| u32::from_str_radix(text, 16).ok()).flatten()
}

impl Line {
    pub(crate) fn new(t: u64, s: Session, n: u32, lost: u32, event: Event) -> Line {
        Line {
            t,
            s,
            n,
            lost,
            event,
        }
    }

    /// The line as JSON, without a line end: the one canonical form.
    pub fn write(&self) -> String {
        let mut out = String::with_capacity(160);
        out.push_str("{\"t\":");
        out.push_str(&self.t.to_string());
        word(&mut out, "s", self.s.as_str());
        number(&mut out, "n", self.n);
        word(&mut out, "e", self.event.name());
        self.event.write(&mut out);
        if self.lost > 0 {
            number(&mut out, "lost", self.lost);
        }
        out.push('}');
        out
    }

    /// Reads one line. Taken only when writing it again gives exactly `text`.
    pub fn read(text: &str) -> Result<Line, Refused> {
        if text.len() > BYTES_MAX {
            return Err(Refused::Form);
        }
        let members = Members::of(text).ok_or(Refused::Form)?;
        let mut fields = Fields {
            bytes: text.as_bytes(),
            members,
        };
        let t = fields.number("t", T_MIN, T_MAX)?;
        let s = fields.word("s", Session::parse)?;
        let n = fields.number("n", 1, N_MAX.into())? as u32;
        let name = fields.opt_quoted("e")?.ok_or(Refused::Field)?;
        let event = fields.event(name)?;
        let lost = fields.opt_number("lost", 1, LOST_MAX.into())?.unwrap_or(0) as u32;
        if !fields.members.all_taken() {
            return Err(Refused::Field);
        }
        let line = Line::new(t, s, n, lost, event);
        if line.write() == text {
            Ok(line)
        } else {
            Err(Refused::Form)
        }
    }

    /// The line without what `level` does not record; `None` when nothing of it may stay.
    pub fn for_level(self, level: Level) -> Option<Line> {
        let event = self.event.for_level(level)?;
        Some(Line { event, ..self })
    }

    /// Writes the device into a `start` line; every other line stays as it is.
    pub fn with_device(mut self, device: Device) -> Line {
        if let Event::Start { d, .. } = &mut self.event {
            *d = Some(device);
        }
        self
    }

    /// The device in a `start` line. A line from a page that has one is refused by the receiver.
    pub fn device(&self) -> Option<Device> {
        match self.event {
            Event::Start { d, .. } => d,
            _ => None,
        }
    }

    /// Milliseconds since 1970, by the device's clock.
    pub fn t(&self) -> u64 {
        self.t
    }

    pub fn session(&self) -> Session {
        self.s
    }

    pub fn n(&self) -> u32 {
        self.n
    }

    /// How many lines were dropped since the line before this one.
    pub fn lost(&self) -> u32 {
        self.lost
    }

    /// What happened.
    pub fn event(&self) -> &Event {
        &self.event
    }

    pub fn is_start(&self) -> bool {
        matches!(self.event, Event::Start { .. })
    }
}

impl std::fmt::Debug for Line {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Line({})", self.write())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = r#"{"t":1766458683214,"s":"k3f9a1","n":12,"#;

    fn line(rest: &str) -> String {
        format!("{HEAD}{rest}}}")
    }

    #[test]
    fn a_start_line_takes_the_stricter_of_its_level_and_the_one_given() {
        for claimed in [Level::Full, Level::Strict, Level::NoKeys] {
            for given in [Level::Full, Level::Strict, Level::NoKeys] {
                let start = line(&format!(
                    r#""e":"start","kit":"0.13.0","win":[390,844],"in":"touch","as":"app","how":"cold","lv":"{}""#,
                    claimed.word()
                ));
                let kept = Line::read(&start)
                    .expect("a line")
                    .for_level(given)
                    .expect("a start stays")
                    .write();
                let want = format!(r#""lv":"{}""#, claimed.max(given).word());
                assert!(kept.contains(&want), "{claimed:?} {given:?}: {kept}");
            }
        }
    }

    /// One line of every kind, with every optional field and without.
    fn examples() -> Vec<String> {
        [
            r#""e":"start","d":"7c2e","b":"9f31c2aa","kit":"0.13.0","win":[412,780],"in":"touch","as":"app","how":"cold","lv":"full","ms":640"#,
            r#""e":"start","kit":"0.13.0","win":[1,10000],"in":"mouse","as":"tab","how":"reload","lv":"nokeys""#,
            r#""e":"go","p":"/week","to":"/recipes/:","how":"link","ms":5400,"deep":35,"did":2"#,
            r#""e":"press","p":"/recipes/:","at":"sheet1/form1/button2","k":"button","v":"danger-text","i":"check","u":"save-week","x":82,"y":91,"deep":2.4,"by":"touch","r":"close","lag":240,"rep":7,"ms":1900,"held":1,"swipe":1,"lost":3"#,
            r#""e":"press","p":"nav2/:","at":"bar/tab2","k":"tab","x":0,"y":100,"deep":0,"by":"key","r":"none""#,
            r#""e":"miss","p":"/","at":"main/card2/text","x":40,"y":55,"by":"touch""#,
            r#""e":"miss","p":"/","at":"main/card2","x":40,"y":55,"by":"pen""#,
            r#""e":"open","p":"/","at":"sheet1","k":"sheet","u":"new-entry","from":"main/card1/button3""#,
            r#""e":"open","p":"/","at":"more","k":"more""#,
            r#""e":"close","p":"/","at":"sheet1","k":"sheet","how":"action","ms":8200,"did":3"#,
            r#""e":"change","p":"/settings","at":"main/card2/select1","k":"select","u":"unit","to":3,"of":5"#,
            r#""e":"change","p":"/settings","at":"main/switch1","k":"switch""#,
            r#""e":"edit","p":"/settings","at":"main/form1/text2","k":"text","ms":6400"#,
            r#""e":"edit","p":"/settings","at":"main/form1/number1","k":"number","u":"amount""#,
            r#""e":"scroll","p":"/","in":"sheet1","a":0,"b":96,"scr":2.3,"ms":620,"v":4.1,"turn":0,"stop":0,"end":1,"by":"touch""#,
            r#""e":"wait","p":"/week","at":"main","k":"page","ms":300"#,
            r#""e":"note","p":"/week","at":"toast","k":"refusal""#,
            r#""e":"fault","p":"/week","k":"panic""#,
            r#""e":"keys","p":"/week","tab":9,"arrow":0,"esc":1,"cut":0,"ms":4100"#,
            r#""e":"clip","p":"/week","at":"main/card1","k":"copy""#,
            r#""e":"size","win":[780,360],"k":"turn""#,
            r#""e":"away","p":"/week","ms":5000"#,
            r#""e":"end","p":"/week","ms":412000,"act":95000,"press":21"#,
        ]
        .map(line)
        .to_vec()
    }

    #[test]
    fn every_kind_of_line_is_read_and_written_as_it_was() {
        for text in examples() {
            let read = Line::read(&text).unwrap_or_else(|why| panic!("{why:?}: {text}"));
            assert_eq!(read.write(), text);
            assert_eq!(read.t(), 1_766_458_683_214);
            assert_eq!(read.session().as_str(), "k3f9a1");
            assert_eq!(read.n(), 12);
        }
    }

    fn refused(text: &str) -> Refused {
        match Line::read(text) {
            Ok(_) => panic!("taken: {text}"),
            Err(why) => why,
        }
    }

    #[test]
    fn what_is_not_the_written_form_is_refused() {
        let go = line(r#""e":"go","p":"/week","to":"/","how":"link","ms":5,"deep":35,"did":2"#);
        assert!(Line::read(&go).is_ok());
        for (from, to, why) in [
            // A space, another order, a number as a decimal or with a zero before it.
            (r#""did":2"#, r#""did": 2"#, Refused::Form),
            (
                r#""deep":35,"did":2"#,
                r#""did":2,"deep":35"#,
                Refused::Form,
            ),
            (r#""did":2"#, r#""did":2.0"#, Refused::Field),
            (r#""did":2"#, r#""did":02"#, Refused::Form),
            (r#""did":2"#, r#""did":2,"note":1"#, Refused::Field),
            (r#""did":2"#, r#""did":2,"did":2"#, Refused::Field),
            (r#","did":2"#, "", Refused::Field),
            (r#""did":2"#, r#""did":1000"#, Refused::Range),
            (r#""deep":35"#, r#""deep":101"#, Refused::Range),
            (r#""ms":5"#, r#""ms":86400001"#, Refused::Range),
            (r#""how":"link""#, r#""how":"Link""#, Refused::Word),
            (r#""how":"link""#, r#""how":"l\u0069nk""#, Refused::Form),
            (r#""how":"link""#, r#""how":1"#, Refused::Field),
            (r#""p":"/week""#, r#""p":"/w\u00e4k""#, Refused::Form),
            (r#""p":"/week""#, "\"p\":\"/w\u{e4}k\"", Refused::Word),
            (r#""p":"/week""#, r#""p":"/Week""#, Refused::Word),
            (r#""p":"/week""#, r#""p":"/w k""#, Refused::Word),
            (r#""p":"/week""#, r#""p":"/17""#, Refused::Word),
            (r#""e":"go""#, r#""e":"gone""#, Refused::Word),
            (r#""s":"k3f9a1""#, r#""s":"K3F9A1""#, Refused::Word),
            (r#""n":12"#, r#""n":0"#, Refused::Range),
            (r#""n":12"#, r#""n":3002"#, Refused::Range),
            (
                r#""t":1766458683214"#,
                r#""t":1599999999999"#,
                Refused::Range,
            ),
            (
                r#""t":1766458683214"#,
                r#""t":4102444800001"#,
                Refused::Range,
            ),
            (r#""did":2"#, r#""did":2,"lost":0"#, Refused::Range),
        ] {
            let text = go.replacen(from, to, 1);
            assert_ne!(text, go, "{from} is not there");
            assert_eq!(refused(&text), why, "{text}");
        }
        let long_p = go.replace(
            "\"/week\"",
            &format!("\"/{}/{}\"", "a".repeat(32), "b".repeat(31)),
        );
        assert_eq!(refused(&long_p), Refused::Word);
        assert_eq!(refused(""), Refused::Form);
        assert_eq!(refused("{}"), Refused::Form);
        assert_eq!(refused(&format!("{go}\n")), Refused::Form);
        assert_eq!(refused(&format!(" {go}")), Refused::Form);
        assert_eq!(refused(&go[..go.len() - 1]), Refused::Form);
        // 513 bytes are refused before anything is parsed: 512 of the same shape are read as far
        // as the route, which is none.
        let padded = |bytes: usize| {
            let short = line(r#""e":"go","p":"""#).len();
            line(&format!(r#""e":"go","p":"{}""#, "a".repeat(bytes - short)))
        };
        assert_eq!((padded(512).len(), padded(513).len()), (512, 513));
        assert_eq!(refused(&padded(512)), Refused::Word);
        assert_eq!(refused(&padded(513)), Refused::Form);
    }

    #[test]
    fn names_places_and_the_fields_of_a_press() {
        let press = line(
            r#""e":"press","p":"/","at":"main/card1/button1","k":"button","u":"save","x":1,"y":2,"deep":0.5,"by":"touch","r":"go""#,
        );
        assert!(Line::read(&press).is_ok());
        for (from, to, why) in [
            (r#""u":"save""#, r#""u":"Save""#, Refused::Word),
            (
                r#""u":"save""#,
                r#""u":"abcdefghijklmnopqrstuvwxy""#,
                Refused::Word,
            ),
            ("main/card1/button1", "main/card1/knob1", Refused::Word),
            ("main/card1/button1", "main/card1/text", Refused::Word),
            (r#""deep":0.5"#, r#""deep":0.55"#, Refused::Form),
            (r#""deep":0.5"#, r#""deep":100"#, Refused::Range),
            (r#""deep":0.5"#, r#""deep":2.0"#, Refused::Form),
            (r#""r":"go""#, r#""r":"go","lag":200"#, Refused::Range),
            (r#""r":"go""#, r#""r":"go","rep":1"#, Refused::Range),
            (r#""r":"go""#, r#""r":"go","ms":100"#, Refused::Field),
            (r#""r":"go""#, r#""r":"go","held":0"#, Refused::Range),
            (r#""x":1"#, r#""x":101"#, Refused::Range),
        ] {
            let text = press.replacen(from, to, 1);
            assert_ne!(text, press, "{from} is not there");
            assert_eq!(refused(&text), why, "{text}");
        }
        for wrong in [
            r#""e":"miss","p":"/","at":"main/card1/button1","x":1,"y":2,"by":"touch""#,
            r#""e":"wait","p":"/","at":"main","k":"page","ms":299"#,
            r#""e":"away","p":"/","ms":4999"#,
            r#""e":"size","win":[0,360],"k":"turn""#,
            r#""e":"size","win":[780,10001],"k":"turn""#,
            r#""e":"start","d":"7C2E","kit":"0.13.0","win":[1,1],"in":"mouse","as":"tab","how":"cold","lv":"full""#,
            r#""e":"start","kit":"0.13","win":[1,1],"in":"mouse","as":"tab","how":"cold","lv":"full""#,
        ] {
            assert!(Line::read(&line(wrong)).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_refusal_says_nothing_of_what_came() {
        let why = Line::read(r#"{"t":"secretword"}"#).expect_err("refused");
        assert_eq!(format!("{why:?}"), "Field");
    }

    /// A small fixed random sequence (xorshift), so that a failure can be repeated.
    fn random(state: &mut u64) -> usize {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        (*state >> 1) as usize
    }

    #[test]
    fn no_changed_line_makes_reading_panic() {
        let examples = examples();
        let pieces: &[&str] = &[
            "\"",
            "\\",
            "{",
            "}",
            "[",
            "]",
            ",",
            ":",
            ".",
            "-",
            " ",
            "0",
            "9",
            "99999999999999999999",
            "\u{e4}",
            "\u{1F600}",
            "\u{0}",
            "/",
            "e",
            "\"e\":\"press\"",
            "true",
            "null",
        ];
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut taken = 0;
        for _ in 0..100_000 {
            let mut chars: Vec<char> = examples[random(&mut state) % examples.len()]
                .chars()
                .collect();
            for _ in 0..=random(&mut state) % 4 {
                let at = random(&mut state) % (chars.len() + 1);
                let piece = pieces[random(&mut state) % pieces.len()];
                match random(&mut state) % 4 {
                    0 if at < chars.len() => {
                        chars.remove(at);
                    }
                    1 => {
                        for (i, c) in piece.chars().enumerate() {
                            chars.insert(at + i, c);
                        }
                    }
                    2 if at < chars.len() => chars[at] = piece.chars().next().unwrap_or('x'),
                    _ => chars.truncate(at),
                }
            }
            let text: String = chars.into_iter().collect();
            if let Ok(read) = Line::read(&text) {
                assert_eq!(read.write(), text);
                for level in Level::ALL {
                    if let Some(kept) = read.clone().for_level(*level) {
                        assert!(Line::read(&kept.write()).is_ok(), "{}", kept.write());
                    }
                }
                taken += 1;
            }
        }
        // Some changes leave a good line (another digit): the rest of the walk was run.
        assert!(taken > 100, "{taken}");
    }

    #[test]
    fn a_stricter_level_takes_out_what_it_does_not_record() {
        let at = |level, text: &str| {
            Line::read(&line(text))
                .expect(text)
                .for_level(level)
                .map(|kept| kept.write())
        };
        for text in examples() {
            let read = Line::read(&text).expect("an example");
            assert_eq!(read.clone().for_level(Level::Full), Some(read.clone()));
            for level in [Level::Strict, Level::NoKeys] {
                if let Some(kept) = read.clone().for_level(level) {
                    assert_eq!(Line::read(&kept.write()), Ok(kept.clone()), "{text}");
                    assert_eq!(kept.clone().for_level(level), Some(kept.clone()), "{text}");
                }
            }
        }
        for level in [Level::Strict, Level::NoKeys] {
            for (full, kept) in [
                (
                    r#""e":"press","p":"/","at":"main/list7/row8","k":"row","x":1,"y":2,"deep":0,"by":"touch","r":"go""#,
                    r#""e":"press","p":"/","at":"main/list6/row6","k":"row","x":1,"y":2,"deep":0,"by":"touch","r":"go""#,
                ),
                (
                    r#""e":"miss","p":"/","at":"main/card3/text","x":1,"y":2,"by":"touch""#,
                    r#""e":"miss","p":"/","at":"main/card2","x":1,"y":2,"by":"touch""#,
                ),
                (
                    r#""e":"change","p":"/","at":"main/select1","k":"select","to":3,"of":5"#,
                    r#""e":"change","p":"/","at":"main/select1","k":"select","of":5"#,
                ),
                (
                    r#""e":"open","p":"/","at":"sheet1","k":"sheet","from":"main/list2/row30""#,
                    r#""e":"open","p":"/","at":"sheet1","k":"sheet","from":"main/list2/row21""#,
                ),
            ] {
                assert_eq!(at(level, full), Some(line(kept)), "{full}");
            }
            assert_eq!(
                at(level, r#""e":"clip","p":"/","at":"main","k":"copy""#),
                None
            );
        }
        let edit = r#""e":"edit","p":"/","at":"main/form1/text1","k":"text","ms":6400"#;
        assert_eq!(
            at(Level::Strict, edit),
            Some(line(
                r#""e":"edit","p":"/","at":"main/form1/text1","k":"text""#
            ))
        );
        // What strict keeps and nothing from the keyboard does not.
        for keyboard in [
            edit,
            r#""e":"keys","p":"/","tab":1,"arrow":0,"esc":0,"cut":0,"ms":0"#,
            r#""e":"press","p":"/","at":"main","k":"button","x":1,"y":2,"deep":0,"by":"key","r":"go""#,
            r#""e":"miss","p":"/","at":"main","x":1,"y":2,"by":"key""#,
            r#""e":"scroll","p":"/","in":"main","a":0,"b":9,"scr":1,"ms":0,"v":1,"turn":0,"stop":0,"end":0,"by":"key""#,
            r#""e":"close","p":"/","at":"sheet1","k":"sheet","how":"escape","ms":1,"did":0"#,
            r#""e":"size","win":[412,500],"k":"keyboard""#,
        ] {
            assert!(at(Level::Strict, keyboard).is_some(), "{keyboard}");
            assert_eq!(at(Level::NoKeys, keyboard), None, "{keyboard}");
        }
        let live = r#""e":"press","p":"/","at":"main","k":"button","x":1,"y":2,"deep":0,"by":"mouse","r":"live""#;
        assert_eq!(at(Level::Strict, live), Some(line(live)));
        assert_eq!(
            at(Level::NoKeys, live),
            Some(line(&live.replace("live", "change")))
        );
    }

    #[test]
    fn the_receiver_writes_the_device_into_a_start_line() {
        let start = line(
            r#""e":"start","kit":"0.13.0","win":[412,780],"in":"touch","as":"app","how":"cold","lv":"full""#,
        );
        let read = Line::read(&start).expect("a start");
        assert!(read.is_start());
        assert_eq!(read.device(), None);
        let signed = read.with_device(Device(0x7c2e));
        assert_eq!(signed.device(), Some(Device(0x7c2e)));
        assert_eq!(
            signed.write(),
            start.replace(r#""kit""#, r#""d":"7c2e","kit""#)
        );
        let other = Line::read(&line(r#""e":"fault","p":"/","k":"script""#)).expect("a fault");
        assert_eq!(other.clone().with_device(Device(1)), other);
        assert!(!other.is_start());
    }

    #[test]
    fn the_version_of_the_kit_is_three_numbers() {
        assert_eq!(Version::KIT.write(), env!("CARGO_PKG_VERSION"));
        assert_eq!(Version::parse("0.13.0"), Some(Version(0, 13, 0)));
        for bad in [
            "",
            "0.13",
            "0.13.0.1",
            "0..1",
            "a.b.c",
            "0.13.1000",
            "+1.2.3",
        ] {
            assert_eq!(Version::parse(bad), None, "{bad}");
        }
    }
}

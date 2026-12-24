//! The rules of the log: a [`Recorder`] takes facts with their time and gives lines. It knows no
//! browser and has no clock of its own. The script of server pages keeps the same rules; the cases
//! in `tests/contract/uilog/cases.json` run through both.
//!
//! | What | Rule |
//! |---|---|
//! | result of a press | the first of go, open, close, `Set` (change), busy within 600 ms; else a `Mutated` alone gives `change`, or `live` when the page had also changed in the second before the press; nothing gives `none`; a control that is off gives `off` |
//! | order | a press waits for its result and its repeats, but every other line first sends it out |
//! | repeats | presses on the same place, each within 1.5 s of the last, are one line: `rep`, and `ms` from first to last |
//! | lag | from the press to the first change on the screen, only above 200 ms; looked for as long as the result, so a later change gives none |
//! | scroll | one line per run in one place; it ends after 1 s of rest, or with a press, go, open or close |
//! | slider, stepper | one `change` when it rests for 800 ms |
//! | keys | one line per run; a press or 2 s of rest ends it |
//! | size | the settled value after 500 ms |
//! | away, wait | only from 5 s; only from 300 ms, written when it ends |
//! | closing | the cause within 400 ms before it, else `action` after a press inside in that time, else `code` |
//! | back, forward | a step back to the page the last step back left is `forward` |
//! | minute | 60 lines at once and 2 more a second; below 30 `scroll`, `keys`, `size`, `miss` go; below 10 only `go`, `open`, `close`, `fault`, `end`; at 0 only `end` |
//! | session | after 3000 lines only `end` |
//!
//! **Without keys** ([`Level::NoKeys`]) the recorder takes no fact from the keyboard, a change on
//! the screen gives a line only within 1 s after a press or a miss (or after the start), and a press
//! on a text, number or date field takes no result and no lag from what follows (that may be the
//! typing), so that nothing tells what was typed.

use super::SESSION_LINES;
use super::line::{
    AWAY_MIN, COUNT_MAX, LAG_MAX, LAG_MIN, LOST_MAX, MS_MAX, T_MAX, T_MIN, TENTHS_MAX, WAIT_MIN,
    WIN_MAX,
};
use super::line::{
    By, ClipKind, CloseHow, EditKind, Event, FaultKind, GoHow, Input, LayerKind, Line, Load, Mode,
    Outcome, SizeKind, Version,
};
use super::place::{Kind, Place, Variant, Zone};
use super::words::{Level, Note, Route, Session, Wait, Word};
use crate::Icon;

/// The budget of the minute, in thousandths of a line so that no sum is ever a fraction off: a line
/// costs one [`A_LINE`], a session starts with 60 and holds no more, and 2 come back each second.
const A_LINE: f64 = 1_000.0;
const BUDGET: f64 = 60.0 * A_LINE;
const BACK_A_MS: f64 = 2.0;
/// Below this many, the lines that can be missed go; below the second, only the pages.
const BUDGET_LOW: f64 = 30.0 * A_LINE;
const BUDGET_LAST: f64 = 10.0 * A_LINE;
/// What followed a press is looked for this long, and a change this long before it is `live`.
const RESULT_MS: f64 = 600.0;
const LIVE_MS: f64 = 1_000.0;
/// Presses on one place this close together are one line.
const REPEAT_MS: f64 = 1_500.0;
/// A scroll run ends after this much rest; a shorter rest of this much is a stop in it.
const SCROLL_REST_MS: f64 = 1_000.0;
const STOP_MS: f64 = 500.0;
/// Movement without input this close to the last one belongs to the run (a fling).
const FLING_MS: f64 = 300.0;
/// The top speed is taken over this long.
const SPEED_MS: f64 = 100.0;
/// Under this many screens a run is no line.
const SCROLL_LEAST: f64 = 0.1;
const SLIDE_REST_MS: f64 = 800.0;
const KEYS_REST_MS: f64 = 2_000.0;
const SIZE_REST_MS: f64 = 500.0;
const CAUSE_MS: f64 = 400.0;
/// Without keys, a change on the screen counts this long after a press or a miss.
const AFTER_PRESS_MS: f64 = 1_000.0;
/// A gap between two acts up to this long is time the person was active.
const ACTIVE_MS: f64 = 10_000.0;
/// How many open layers, waits and scroll positions are kept at most.
const KEPT: usize = 32;

/// What a session begins with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Start {
    /// The page the session begins on.
    pub page: Route,
    /// The window, width and height in CSS pixels.
    pub win: [u32; 2],
    pub input: Input,
    pub mode: Mode,
    pub how: Load,
    /// The first eight hex digits of the app's build.
    pub build: Option<u32>,
    /// From the start of the navigation until the page could be used.
    pub ms: Option<u32>,
    /// The version of the code that captures; [`Version::KIT`] from [`Start::new`].
    pub kit: Version,
}

impl Start {
    /// A start without a build and a load time.
    pub fn new(page: Route, win: [u32; 2], input: Input, mode: Mode, how: Load) -> Start {
        Start {
            page,
            win,
            input,
            mode,
            how,
            build: None,
            ms: None,
            kit: Version::KIT,
        }
    }
}

/// What made a layer close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    Escape,
    Outside,
    Button,
    Back,
}

/// A key outside a text field. Never which letter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Tab,
    Arrow,
    Escape,
    /// A shortcut of the app ran.
    Shortcut,
}

/// A fact: what the page saw. Percentages and decimals are rounded by the recorder, and a number
/// above its limit is cut to it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Raw {
    /// Another page.
    Went {
        to: Route,
        how: GoHow,
    },
    /// A press on a control. `off`: it was disabled.
    Press {
        at: Place,
        k: Kind,
        v: Option<Variant>,
        i: Option<Icon>,
        u: Option<Word>,
        /// Where in the window, in percent.
        x: f64,
        y: f64,
        /// Screens below the top of its page or sheet.
        deep: f64,
        by: By,
        off: bool,
        held: bool,
        swipe: bool,
    },
    /// A press that hit nothing pressable.
    Miss {
        at: Place,
        x: f64,
        y: f64,
        by: By,
    },
    /// The page changed.
    Mutated,
    /// The pressed control is at work.
    Busy,
    /// A sheet, menu, fold, More list or picture view opened. Without `from` the place of the
    /// press that opened it is taken.
    Opened {
        at: Place,
        k: LayerKind,
        u: Option<Word>,
        from: Option<Place>,
    },
    /// Why the next close happens.
    Cause(Cause),
    Closed {
        at: Place,
        k: LayerKind,
    },
    /// A switch, choice, tab, slider or stepper has a new position.
    Set {
        at: Place,
        k: Kind,
        u: Option<Word>,
        to: Option<u32>,
        of: Option<u32>,
    },
    /// A field was changed and left.
    Edited {
        at: Place,
        k: EditKind,
        u: Option<Word>,
        ms: Option<f64>,
    },
    /// Where a scrolling box stands, in CSS pixels. `by`: what moved it, a finger, the wheel or a
    /// key in the 300 ms before; `None`: nothing did, the program moved it.
    Scrolled {
        at: Place,
        top: f64,
        view: f64,
        full: f64,
        by: Option<By>,
    },
    /// The person waits for something; `id` tells the end apart.
    Waits {
        id: u64,
        at: Place,
        k: Wait,
    },
    Waited {
        id: u64,
    },
    /// An error, warning or other note is shown.
    Noted {
        at: Place,
        k: Note,
    },
    Fault(FaultKind),
    Key(Key),
    Clip {
        at: Place,
        k: ClipKind,
    },
    /// The window has a new size.
    Sized {
        win: [u32; 2],
        k: SizeKind,
    },
    /// The page is hidden.
    Hidden,
    /// The page is seen again.
    Shown,
}

/// A press that waits for its result and its repeats.
struct Pending {
    first: f64,
    last: f64,
    page: Route,
    at: Place,
    k: Kind,
    v: Option<Variant>,
    i: Option<Icon>,
    u: Option<Word>,
    x: u8,
    y: u8,
    deep: u16,
    by: By,
    off: bool,
    held: bool,
    swipe: bool,
    /// Without keys, a press on a field: what follows may be typing, so none of it counts.
    typed: bool,
    count: u16,
    result: Option<Outcome>,
    mutated: bool,
    live_before: bool,
    /// Whether the first change on the screen was seen.
    changed: bool,
    lag: Option<u32>,
}

/// A scroll run.
struct Run {
    at: Place,
    page: Route,
    by: By,
    first: f64,
    last: f64,
    a: u8,
    b: u8,
    view: f64,
    moved: f64,
    down: bool,
    turns: u16,
    stops: u16,
    speed: f64,
    /// The movements of the last 100 ms.
    recent: Vec<(f64, f64)>,
    end: bool,
}

/// A slider or stepper that moves.
struct Slide {
    first: f64,
    last: f64,
    page: Route,
    at: Place,
    k: Kind,
    u: Option<Word>,
    to: Option<u16>,
    of: Option<u16>,
    /// Whether it gives a line (without keys: whether a press began it).
    kept: bool,
}

struct KeyRun {
    first: f64,
    last: f64,
    page: Route,
    tab: u16,
    arrow: u16,
    esc: u16,
    cut: u16,
}

struct Resize {
    last: f64,
    win: [u16; 2],
    k: SizeKind,
}

struct Layer {
    at: Place,
    k: LayerKind,
    since: f64,
    did: u16,
}

struct Waiting {
    id: u64,
    page: Route,
    at: Place,
    k: Wait,
    since: f64,
}

/// What is closed by the clock.
#[derive(Clone, Copy)]
enum Due {
    Press,
    Scroll,
    Slide,
    Keys,
    Size,
}

/// The rules of the log, for one session. Feed it facts with [`feed`](Recorder::feed), call
/// [`tick`](Recorder::tick) at [`next_tick`](Recorder::next_tick), and [`leave`](Recorder::leave)
/// when the page goes. Times are milliseconds since 1970 and do not go back.
pub struct Recorder {
    level: Level,
    session: Session,
    /// The start line, until the first call writes it.
    start: Option<Start>,
    started: f64,
    input: Input,
    page: Route,
    page_since: f64,
    page_presses: u16,
    page_deep: u8,
    presses: u16,
    active: f64,
    last_act: Option<f64>,
    /// The last press or miss that was taken (without keys: what follows it may be written).
    anchor: f64,
    n: u32,
    last_t: u64,
    tokens: f64,
    tokens_at: f64,
    lost: u32,
    ended: bool,
    press: Option<Pending>,
    run: Option<Run>,
    slide: Option<Slide>,
    keys: Option<KeyRun>,
    size: Option<Resize>,
    waits: Vec<Waiting>,
    layers: Vec<Layer>,
    cause: Option<(Cause, f64)>,
    last_press: Option<(Place, f64)>,
    mutated_at: Option<f64>,
    /// Where each scrolling box was last seen.
    tops: Vec<(Place, f64)>,
    /// The page the last step back left.
    back_from: Option<Route>,
    hidden: Option<f64>,
}

/// A number of milliseconds, cut to what a line holds.
fn millis(from: f64, to: f64) -> u32 {
    (to - from).round().clamp(0.0, f64::from(MS_MAX)) as u32
}

/// A percentage, rounded.
fn percent(value: f64) -> u8 {
    value.round().clamp(0.0, 100.0) as u8
}

/// The top of a scrolling box within what it can scroll; `None` for numbers that say nothing.
fn scroll_top(top: f64, view: f64, full: f64) -> Option<f64> {
    (view > 0.0 && top.is_finite() && full.is_finite())
        .then(|| top.clamp(0.0, (full - view).max(0.0)))
}

/// A decimal as tenths, rounded.
fn tenths(value: f64) -> u16 {
    (value * 10.0).round().clamp(0.0, f64::from(TENTHS_MAX)) as u16
}

/// A position in a group: from 1, at most 999; 0 is none.
fn position(value: Option<u32>) -> Option<u16> {
    value
        .filter(|v| *v > 0)
        .map(|v| v.min(u32::from(COUNT_MAX)) as u16)
}

fn window(win: [u32; 2]) -> [u16; 2] {
    win.map(|side| side.clamp(1, u32::from(WIN_MAX)) as u16)
}

fn one_more(count: u16) -> u16 {
    (count + 1).min(COUNT_MAX)
}

impl Recorder {
    /// A new session that begins at `now`. Its start line comes with the first call.
    pub fn new(start: Start, session: Session, level: Level, now: f64) -> Recorder {
        Recorder {
            level,
            session,
            start: Some(start),
            started: now,
            input: start.input,
            page: start.page,
            page_since: now,
            page_presses: 0,
            page_deep: 0,
            presses: 0,
            active: 0.0,
            last_act: None,
            anchor: now,
            n: 0,
            last_t: 0,
            tokens: BUDGET,
            tokens_at: now,
            lost: 0,
            ended: false,
            press: None,
            run: None,
            slide: None,
            keys: None,
            size: None,
            waits: Vec::new(),
            layers: Vec::new(),
            cause: None,
            last_press: None,
            mutated_at: None,
            tops: Vec::new(),
            back_from: None,
            hidden: None,
        }
    }

    /// Takes a fact that happened at `now`.
    pub fn feed(&mut self, now: f64, raw: Raw, out: &mut Vec<Line>) {
        if self.ended {
            return;
        }
        self.tick(now, out);
        let no_keys = self.level == Level::NoKeys;
        match raw {
            // Without keys a key scroll is nothing, but the box stands where it took it: the next
            // movement by hand is measured from there.
            Raw::Scrolled {
                at,
                top,
                view,
                full,
                by: Some(By::Key),
            } if no_keys => {
                if let Some(top) = scroll_top(top, view, full) {
                    self.stands_at(at, top);
                }
            }
            Raw::Press { by: By::Key, .. }
            | Raw::Miss { by: By::Key, .. }
            | Raw::Key(_)
            | Raw::Edited { .. }
            | Raw::Clip { .. }
            | Raw::Cause(Cause::Escape)
            | Raw::Sized {
                k: SizeKind::Keyboard,
                ..
            } if no_keys => {}
            Raw::Press {
                at,
                k,
                v,
                i,
                u,
                x,
                y,
                deep,
                by,
                off,
                held,
                swipe,
            } => {
                self.end_run(now, out);
                self.end_keys(now, out);
                self.end_slide_elsewhere(at, now, out);
                let same = self.press.as_ref().is_some_and(|p| {
                    (p.page, p.at, p.k, p.u, p.held, p.swipe, p.off)
                        == (self.page, at, k, u, held, swipe, off)
                        && now - p.last <= REPEAT_MS
                        && p.count < COUNT_MAX
                });
                if same {
                    if let Some(p) = &mut self.press {
                        p.count += 1;
                        p.last = now;
                    }
                } else {
                    self.flush_press(now, out);
                    self.press = Some(Pending {
                        first: now,
                        last: now,
                        page: self.page,
                        at,
                        k,
                        v,
                        i,
                        u,
                        x: percent(x),
                        y: percent(y),
                        deep: tenths(deep),
                        by,
                        off,
                        held,
                        swipe,
                        typed: no_keys && matches!(k, Kind::Text | Kind::Number | Kind::Date),
                        count: 1,
                        result: off.then_some(Outcome::Off),
                        mutated: false,
                        live_before: self.mutated_at.is_some_and(|m| now - m <= LIVE_MS),
                        changed: false,
                        lag: None,
                    });
                }
                self.presses = one_more(self.presses);
                self.page_presses = one_more(self.page_presses);
                for layer in &mut self.layers {
                    if layer.at.holds(at) {
                        layer.did = one_more(layer.did);
                    }
                }
                self.last_press = Some((at, now));
                self.anchor = now;
                self.act(now);
            }
            Raw::Miss { at, x, y, by } => {
                self.end_run(now, out);
                self.end_keys(now, out);
                self.end_slide_elsewhere(at, now, out);
                self.anchor = now;
                self.act(now);
                let event = Event::Miss {
                    p: self.page,
                    at,
                    x: percent(x),
                    y: percent(y),
                    by,
                };
                self.emit(now, now, event, out);
            }
            Raw::Mutated => {
                self.screen_changed(now);
                if let Some(p) = &mut self.press
                    && !p.typed
                    && now - p.first <= RESULT_MS
                {
                    p.mutated = true;
                }
                self.mutated_at = Some(now);
            }
            Raw::Busy => self.followed(now, Outcome::Busy),
            Raw::Went { to, how } => self.went(now, to, how, out),
            Raw::Opened { at, k, u, from } => {
                self.followed(now, Outcome::Open);
                self.end_run(now, out);
                let from = from.or_else(|| {
                    self.last_press
                        .filter(|(place, t)| now - t <= RESULT_MS && !at.holds(*place))
                        .map(|(place, _)| place)
                });
                if self.after_a_press(now) {
                    let event = Event::Open {
                        p: self.page,
                        at,
                        k,
                        u,
                        from,
                    };
                    self.emit(now, now, event, out);
                }
                self.layers.retain(|l| (l.at, l.k) != (at, k));
                if self.layers.len() == KEPT {
                    self.layers.remove(0);
                }
                self.layers.push(Layer {
                    at,
                    k,
                    since: now,
                    did: 0,
                });
                // What opens stands at its top.
                self.tops.retain(|(place, _)| !at.holds(*place));
            }
            Raw::Cause(cause) => {
                if cause == Cause::Back && self.input == Input::Touch {
                    self.anchor = now;
                }
                self.cause = Some((cause, now));
            }
            Raw::Closed { at, k } => self.closed(now, at, k, out),
            Raw::Set { at, k, u, to, of } => {
                self.followed(now, Outcome::Change);
                let (to, of) = (position(to), position(of));
                if matches!(k, Kind::Slider | Kind::Stepper) {
                    match &mut self.slide {
                        Some(slide) if slide.at == at => {
                            slide.last = now;
                            slide.to = to;
                            slide.of = of;
                        }
                        _ => {
                            self.end_slide(now, out);
                            self.slide = Some(Slide {
                                first: now,
                                last: now,
                                page: self.page,
                                at,
                                k,
                                u,
                                to,
                                of,
                                kept: self.after_a_press(now),
                            });
                        }
                    }
                } else {
                    self.end_slide(now, out);
                    if self.after_a_press(now) {
                        let event = Event::Change {
                            p: self.page,
                            at,
                            k,
                            u,
                            to,
                            of,
                        };
                        self.emit(now, now, event, out);
                    }
                }
            }
            Raw::Edited { at, k, u, ms } => {
                let event = Event::Edit {
                    p: self.page,
                    at,
                    k,
                    u,
                    ms: ms.map(|ms| millis(0.0, ms)),
                };
                self.emit(now, now, event, out);
            }
            Raw::Scrolled {
                at,
                top,
                view,
                full,
                by,
            } => self.scrolled(now, at, (top, view, full), by, out),
            Raw::Waits { id, at, k } => {
                if k == Wait::Button {
                    self.followed(now, Outcome::Busy);
                }
                self.waits.retain(|w| w.id != id);
                if self.after_a_press(now) && self.waits.len() < KEPT {
                    self.waits.push(Waiting {
                        id,
                        page: self.page,
                        at,
                        k,
                        since: now,
                    });
                }
            }
            Raw::Waited { id } => {
                if let Some(at) = self.waits.iter().position(|w| w.id == id) {
                    let wait = self.waits.remove(at);
                    self.waited(now, wait, out);
                }
            }
            Raw::Noted { at, k } => {
                if self.after_a_press(now) {
                    let event = Event::Note {
                        p: self.page,
                        at,
                        k,
                    };
                    self.emit(now, now, event, out);
                }
            }
            Raw::Fault(k) => {
                if self.after_a_press(now) {
                    let event = Event::Fault { p: self.page, k };
                    self.emit(now, now, event, out);
                }
            }
            Raw::Key(key) => {
                let page = self.page;
                let run = self.keys.get_or_insert(KeyRun {
                    first: now,
                    last: now,
                    page,
                    tab: 0,
                    arrow: 0,
                    esc: 0,
                    cut: 0,
                });
                run.last = now;
                let count = match key {
                    Key::Tab => &mut run.tab,
                    Key::Arrow => &mut run.arrow,
                    Key::Escape => &mut run.esc,
                    Key::Shortcut => &mut run.cut,
                };
                *count = one_more(*count);
            }
            Raw::Clip { at, k } => {
                let event = Event::Clip {
                    p: self.page,
                    at,
                    k,
                };
                self.emit(now, now, event, out);
            }
            Raw::Sized { win, k } => {
                self.size = Some(Resize {
                    last: now,
                    win: window(win),
                    k,
                });
            }
            Raw::Hidden => {
                self.drain(now, out);
                self.hidden = Some(now);
                self.last_act = None;
            }
            Raw::Shown => {
                if let Some(since) = self.hidden.take() {
                    self.last_act = None;
                    let ms = millis(since, now);
                    if ms >= AWAY_MIN {
                        let event = Event::Away { p: self.page, ms };
                        self.emit(now, now, event, out);
                    }
                }
            }
        }
    }

    /// Writes what has rested long enough.
    pub fn tick(&mut self, now: f64, out: &mut Vec<Line>) {
        if self.ended {
            return;
        }
        self.begin(out);
        while let Some((due, what)) = self.next_due() {
            if due > now {
                break;
            }
            // By the time it was due, not the time of this call: a late call gives the same lines.
            match what {
                Due::Press => self.flush_press(due, out),
                Due::Scroll => self.end_run(due, out),
                Due::Slide => self.end_slide(due, out),
                Due::Keys => self.end_keys(due, out),
                Due::Size => self.end_size(due, out),
            }
        }
    }

    /// When [`tick`](Recorder::tick) must be called; `None`: no timer is needed.
    pub fn next_tick(&self) -> Option<f64> {
        if self.ended {
            None
        } else if self.start.is_some() {
            Some(self.started)
        } else {
            self.next_due().map(|(due, _)| due)
        }
    }

    /// Counts `n` lines that the device had to throw away: the next line says so.
    pub fn add_lost(&mut self, n: u32) {
        self.lost = self.lost.saturating_add(n);
    }

    /// The page goes: writes everything that waits, then `end`. The session takes nothing after it.
    pub fn leave(&mut self, now: f64, out: &mut Vec<Line>) {
        if self.ended {
            return;
        }
        self.tick(now, out);
        self.drain(now, out);
        for wait in std::mem::take(&mut self.waits) {
            self.waited(now, wait, out);
        }
        let event = Event::End {
            p: self.page,
            ms: millis(self.started, now),
            act: millis(0.0, self.active),
            press: self.presses,
        };
        self.emit(now, now, event, out);
        self.ended = true;
    }

    fn begin(&mut self, out: &mut Vec<Line>) {
        if let Some(start) = self.start.take() {
            let event = Event::Start {
                d: None,
                b: start.build,
                kit: start.kit,
                win: window(start.win),
                input: start.input,
                mode: start.mode,
                how: start.how,
                lv: self.level,
                ms: start.ms.map(|ms| ms.min(MS_MAX)),
            };
            self.put(self.started, self.started, event, out);
        }
    }

    /// The earliest thing that waits for the clock, and when it is due.
    fn next_due(&self) -> Option<(f64, Due)> {
        [
            // A repeat may still come at exactly 1.5 s.
            self.press
                .as_ref()
                .map(|p| (p.last + REPEAT_MS + 1.0, Due::Press)),
            self.run
                .as_ref()
                .map(|r| (r.last + SCROLL_REST_MS, Due::Scroll)),
            self.slide
                .as_ref()
                .map(|s| (s.last + SLIDE_REST_MS, Due::Slide)),
            self.keys
                .as_ref()
                .map(|k| (k.last + KEYS_REST_MS, Due::Keys)),
            self.size
                .as_ref()
                .map(|s| (s.last + SIZE_REST_MS, Due::Size)),
        ]
        .into_iter()
        .flatten()
        .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Writes everything that waits for the clock, the oldest first.
    fn drain(&mut self, now: f64, out: &mut Vec<Line>) {
        self.flush_press(now, out);
        let mut waiting = [
            self.run.as_ref().map(|r| (r.first, Due::Scroll)),
            self.slide.as_ref().map(|s| (s.first, Due::Slide)),
            self.keys.as_ref().map(|k| (k.first, Due::Keys)),
            self.size.as_ref().map(|s| (s.last, Due::Size)),
        ];
        // Four at most: a sort of the standard library would be 8 KB of the program of every app.
        loop {
            let next = waiting
                .iter()
                .enumerate()
                .filter_map(|(place, one)| one.map(|(t, what)| (t, place, what)))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, place, what)) = next else {
                break;
            };
            waiting[place] = None;
            match what {
                Due::Press => {}
                Due::Scroll => self.end_run(now, out),
                Due::Slide => self.end_slide(now, out),
                Due::Keys => self.end_keys(now, out),
                Due::Size => self.end_size(now, out),
            }
        }
    }

    /// Without keys, whether a change on the screen at `now` came soon after a press.
    fn after_a_press(&self, now: f64) -> bool {
        self.level != Level::NoKeys || now - self.anchor <= AFTER_PRESS_MS
    }

    /// A press or a movement at `now`, for the active time.
    fn act(&mut self, now: f64) {
        if let Some(before) = self.last_act
            && now - before <= ACTIVE_MS
        {
            self.active += (now - before).max(0.0);
        }
        self.last_act = Some(now);
    }

    /// The screen changed: the first time after a press is its lag.
    fn screen_changed(&mut self, now: f64) {
        if let Some(p) = &mut self.press
            && !p.off
            && !p.typed
            && !p.changed
            && now - p.first <= RESULT_MS
        {
            p.changed = true;
            let lag = (now - p.first).round();
            if lag >= f64::from(LAG_MIN) {
                p.lag = Some(lag.min(f64::from(LAG_MAX)) as u32);
            }
        }
    }

    /// Something followed that may be the result of the press that waits.
    fn followed(&mut self, now: f64, outcome: Outcome) {
        self.screen_changed(now);
        if let Some(p) = &mut self.press
            && !p.typed
            && p.result.is_none()
            && now - p.first <= RESULT_MS
        {
            p.result = Some(outcome);
        }
    }

    fn flush_press(&mut self, now: f64, out: &mut Vec<Line>) {
        let Some(p) = self.press.take() else {
            return;
        };
        let r = p.result.unwrap_or(match (p.mutated, p.live_before) {
            (true, true) => Outcome::Live,
            (true, false) => Outcome::Change,
            (false, _) => Outcome::Nothing,
        });
        let repeated = p.count > 1;
        let event = Event::Press {
            p: p.page,
            at: p.at,
            k: p.k,
            v: p.v,
            i: p.i,
            u: p.u,
            x: p.x,
            y: p.y,
            deep: p.deep,
            by: p.by,
            r,
            lag: p.lag,
            rep: repeated.then_some(p.count),
            ms: repeated.then(|| millis(p.first, p.last)),
            held: p.held,
            swipe: p.swipe,
        };
        self.emit(now, p.first, event, out);
    }

    fn end_run(&mut self, now: f64, out: &mut Vec<Line>) {
        let Some(run) = self.run.take() else {
            return;
        };
        if run.moved < SCROLL_LEAST * run.view {
            return;
        }
        let event = Event::Scroll {
            p: run.page,
            area: run.at,
            a: run.a,
            b: run.b,
            scr: tenths(run.moved / run.view),
            ms: millis(run.first, run.last),
            v: tenths(run.speed),
            turn: run.turns,
            stop: run.stops,
            end: run.end,
            by: run.by,
        };
        self.emit(now, run.first, event, out);
    }

    fn end_slide(&mut self, now: f64, out: &mut Vec<Line>) {
        let Some(slide) = self.slide.take() else {
            return;
        };
        if !slide.kept {
            return;
        }
        let event = Event::Change {
            p: slide.page,
            at: slide.at,
            k: slide.k,
            u: slide.u,
            to: slide.to,
            of: slide.of,
        };
        self.emit(now, slide.first, event, out);
    }

    /// A press or a miss somewhere else ends the slider's run; one on the stepper itself does not,
    /// unless the run gives no line anyway.
    fn end_slide_elsewhere(&mut self, at: Place, now: f64, out: &mut Vec<Line>) {
        if self
            .slide
            .as_ref()
            .is_some_and(|s| !s.kept || !s.at.holds(at))
        {
            self.end_slide(now, out);
        }
    }

    fn end_keys(&mut self, now: f64, out: &mut Vec<Line>) {
        let Some(keys) = self.keys.take() else {
            return;
        };
        let event = Event::Keys {
            p: keys.page,
            tab: keys.tab,
            arrow: keys.arrow,
            esc: keys.esc,
            cut: keys.cut,
            ms: millis(keys.first, keys.last),
        };
        self.emit(now, keys.first, event, out);
    }

    fn end_size(&mut self, now: f64, out: &mut Vec<Line>) {
        let Some(size) = self.size.take() else {
            return;
        };
        let event = Event::Size {
            win: size.win,
            k: size.k,
        };
        self.emit(now, size.last, event, out);
    }

    fn waited(&mut self, now: f64, wait: Waiting, out: &mut Vec<Line>) {
        let ms = millis(wait.since, now);
        if ms >= WAIT_MIN {
            let event = Event::Wait {
                p: wait.page,
                at: wait.at,
                k: wait.k,
                ms,
            };
            self.emit(now, wait.since, event, out);
        }
    }

    fn went(&mut self, now: f64, to: Route, how: GoHow, out: &mut Vec<Line>) {
        let step_back = matches!(how, GoHow::Back | GoHow::Forward);
        let how = if how == GoHow::Back && self.back_from == Some(to) {
            GoHow::Forward
        } else {
            how
        };
        self.back_from = (how == GoHow::Back).then_some(self.page);
        if step_back && self.input == Input::Touch {
            self.anchor = now;
        }
        self.followed(now, Outcome::Go);
        self.end_run(now, out);
        self.end_slide(now, out);
        if self.after_a_press(now) {
            let event = Event::Go {
                p: self.page,
                to,
                how,
                ms: millis(self.page_since, now),
                deep: self.page_deep,
                did: self.page_presses,
            };
            self.emit(now, now, event, out);
        }
        self.page = to;
        self.page_since = now;
        self.page_presses = 0;
        self.page_deep = 0;
        self.tops.retain(|(place, _)| place.zone_of() != Zone::Main);
    }

    fn closed(&mut self, now: f64, at: Place, k: LayerKind, out: &mut Vec<Line>) {
        self.followed(now, Outcome::Close);
        self.end_run(now, out);
        self.end_slide(now, out);
        let layer = self
            .layers
            .iter()
            .rposition(|l| (l.at, l.k) == (at, k))
            .map(|i| self.layers.remove(i));
        let how = match self.cause.take() {
            Some((cause, t)) if now - t <= CAUSE_MS => match cause {
                Cause::Escape => CloseHow::Escape,
                Cause::Outside => CloseHow::Outside,
                Cause::Button => CloseHow::Button,
                Cause::Back => CloseHow::Back,
            },
            _ if self
                .last_press
                .is_some_and(|(place, t)| now - t <= CAUSE_MS && at.holds(place)) =>
            {
                CloseHow::Action
            }
            _ => CloseHow::Code,
        };
        if self.after_a_press(now) {
            let event = Event::Close {
                p: self.page,
                at,
                k,
                how,
                ms: layer.as_ref().map_or(0, |l| millis(l.since, now)),
                did: layer.as_ref().map_or(0, |l| l.did),
            };
            self.emit(now, now, event, out);
        }
        self.tops.retain(|(place, _)| !at.holds(*place));
    }

    fn scrolled(
        &mut self,
        now: f64,
        at: Place,
        (top, view, full): (f64, f64, f64),
        by: Option<By>,
        out: &mut Vec<Line>,
    ) {
        let Some(top) = scroll_top(top, view, full) else {
            return;
        };
        let range = (full - view).max(0.0);
        let along = |top: f64| {
            if range > 0.0 {
                percent(top / range * 100.0)
            } else {
                0
            }
        };
        let before = self.stands_at(at, top);
        let delta = top - before;
        if delta == 0.0 {
            return;
        }
        let flings = self
            .run
            .as_ref()
            .is_some_and(|r| r.at == at && now - r.last < FLING_MS);
        let Some(by) = by.or_else(|| self.run.as_ref().filter(|_| flings).map(|r| r.by)) else {
            return;
        };
        if self.run.as_ref().is_some_and(|r| r.at != at) {
            self.end_run(now, out);
        }
        let down = delta > 0.0;
        match &mut self.run {
            Some(run) => {
                if now - run.last >= STOP_MS {
                    run.stops = one_more(run.stops);
                }
                if down != run.down {
                    run.turns = one_more(run.turns);
                }
                run.down = down;
                run.moved += delta.abs();
                run.last = now;
                run.b = along(top);
                run.view = view;
                run.recent.retain(|(t, _)| now - t < SPEED_MS);
                run.recent.push((now, delta.abs()));
            }
            None => {
                self.run = Some(Run {
                    at,
                    page: self.page,
                    by,
                    first: now,
                    last: now,
                    a: along(before.min(range)),
                    b: along(top),
                    view,
                    moved: delta.abs(),
                    down,
                    turns: 0,
                    stops: 0,
                    speed: 0.0,
                    recent: vec![(now, delta.abs())],
                    end: false,
                });
            }
        }
        if let Some(run) = &mut self.run {
            let moved: f64 = run.recent.iter().map(|(_, d)| d).sum();
            run.speed = run.speed.max(moved / view / (SPEED_MS / 1_000.0));
            run.end |= range - top <= 1.0;
        }
        if at == Place::zone(Zone::Main, 0) {
            self.page_deep = self.page_deep.max(along(top));
        }
        self.act(now);
    }

    /// Notes where the box `at` stands now and gives where it stood; a box that was not seen yet
    /// stood at its top.
    fn stands_at(&mut self, at: Place, top: f64) -> f64 {
        match self.tops.iter_mut().find(|(place, _)| *place == at) {
            Some(seen) => std::mem::replace(&mut seen.1, top),
            None => {
                if self.tops.len() == KEPT {
                    self.tops.remove(0);
                }
                self.tops.push((at, top));
                0.0
            }
        }
    }

    /// Writes a line for `event`, which happened at `t`, unless the level leaves it out; the press
    /// that waits goes first.
    fn emit(&mut self, now: f64, t: f64, event: Event, out: &mut Vec<Line>) {
        let Some(event) = event.for_level(self.level) else {
            return;
        };
        self.flush_press(now, out);
        self.put(now, t, event, out);
    }

    /// The budgets: a line passes, or it is counted as lost.
    fn put(&mut self, now: f64, t: f64, event: Event, out: &mut Vec<Line>) {
        if now > self.tokens_at {
            let back = (now - self.tokens_at) * BACK_A_MS;
            self.tokens = (self.tokens + back).min(BUDGET);
            self.tokens_at = now;
        }
        let passes = match event {
            Event::End { .. } => true,
            _ if self.n >= SESSION_LINES || self.tokens < A_LINE => false,
            Event::Go { .. } | Event::Open { .. } | Event::Close { .. } | Event::Fault { .. } => {
                true
            }
            _ if self.tokens < BUDGET_LAST => false,
            Event::Scroll { .. } | Event::Keys { .. } | Event::Size { .. } | Event::Miss { .. } => {
                self.tokens >= BUDGET_LOW
            }
            _ => true,
        };
        if !passes {
            self.add_lost(1);
            return;
        }
        self.tokens = (self.tokens - A_LINE).max(0.0);
        self.n += 1;
        self.last_t = (t.max(0.0) as u64).clamp(T_MIN, T_MAX).max(self.last_t);
        let lost = self.lost.min(LOST_MAX);
        self.lost -= lost;
        out.push(Line::new(self.last_t, self.session, self.n, lost, event));
    }
}

//! The listeners of the usage log: what happens on the page becomes a fact for the recorder.
//!
//! They sit on the window in the capture phase, before every element (a busy button stops its press
//! from going further), and are passive. An event that a script made is none of the person's. The
//! work that needs the page's layout is done once per press, never per scroll event.
//!
//! What is heard at the level without keys: nothing of `keydown`, `keyup`, `beforeinput`, `input`,
//! `copy` and `paste`; [`KEYBOARD`] holds the listeners that the other levels add.
//!
//! One function compares a key, to count Tab, the arrows and Escape: [`Log::key_down`]. It passes
//! on which of the four it was, never a letter.

use std::cell::Cell;

use aba_core::uilog::{
    By, Cause, ClipKind, GoHow, Key, Kind, LayerKind, Level, Place, Raw, Route, SizeKind, Zone,
};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    Element, Event, HtmlInputElement, KeyboardEvent, MouseEvent, MutationObserver, PointerEvent,
};

use super::page::{self, Look, Over, target_of};
use super::told::Told;
use super::{Ear, Log, enter};
use crate::flows::keys::typing;
use crate::util::{capture_passive, now_ms};

/// A finger that rested this long on a button that takes it has held it.
const HELD_MS: f64 = 490.0;
/// How far a resting finger may move.
const RESTS_PX: f64 = 10.0;
/// The browser's click comes within this time after the finger or the button went up.
const CLICK_MS: f64 = 1_000.0;
/// The click a label gives on to its input comes at once.
const LABEL_MS: f64 = 300.0;
/// What moved a box: input this long before counts.
const MOVED_BY_MS: f64 = 300.0;
/// A box's position is read at most this often.
const SCROLL_EVERY_MS: f64 = 100.0;
/// The changes of the page are watched this long after a press: what it changed shows within 600 ms,
/// and the next press has to know whether the page changes by itself.
const WATCHED_MS: f64 = 10_000.0;
/// A page that changes this long after a press or a step back was changed by it.
const WENT_MS: f64 = 1_000.0;
/// The kit's own step back over a layer's history entry comes within this time.
const OWN_STEP_MS: f64 = 500.0;
/// The window's size is read once it rests.
const SIZE_REST_MS: f64 = 300.0;
/// A viewport that is this much lower while a person types has the keyboard over it.
const KEYBOARD_PX: u32 = 100;
/// So many scrolling boxes are known at once.
const BOXES: usize = 8;

/// The pointer that is down, or was a moment ago.
struct Down {
    since: f64,
    up: Option<f64>,
    at: (f64, f64),
    by: By,
    target: Element,
    quiet: bool,
    /// It was written already (held, swiped, on a control that is off): its click is none.
    used: bool,
    /// It closed a menu: where it hit nothing it was no miss.
    closed: bool,
}

/// A click on a label, whose input gets one of its own from the browser.
struct Labelled {
    t: f64,
    by: By,
    at: (f64, f64),
    /// The label was the control.
    used: bool,
}

struct Layer {
    el: Element,
    at: Place,
    k: LayerKind,
}

/// A box that scrolls.
struct Scroller {
    /// `None`: the page itself.
    el: Option<Element>,
    /// `None`: nothing is recorded for it.
    at: Option<Place>,
    read: f64,
    /// What moved it at an event that was not read yet.
    waits: Option<Option<By>>,
}

/// What the listeners know between two events.
pub(super) struct Watch {
    down: Option<Down>,
    label: Option<Labelled>,
    /// What scrolls now: a finger that is down, or the mouse on a scrollbar.
    holds: Option<By>,
    /// The last time something moved that can scroll.
    moved: Option<(By, f64)>,
    /// How the last press would lead to another page.
    pressed: Option<(GoHow, f64)>,
    /// The app went to another page, and it is not known yet whether a step back did it.
    went: Option<(f64, Route)>,
    popped: f64,
    own_step: f64,
    escaped: f64,
    arrow: f64,
    /// A key that may turn out to be a shortcut of the app.
    chord: Option<KeyboardEvent>,
    /// The field that is being filled, since when.
    filling: Option<(Element, f64)>,
    slider: Option<(Element, Place)>,
    layers: Vec<Layer>,
    boxes: Vec<Scroller>,
    changes: MutationObserver,
    /// Until when `changes` is connected.
    watched: Option<f64>,
    resized: Option<f64>,
    view: View,
}

/// The window as it was when it last rested. A press takes its size from here: to ask the browser
/// costs a tenth of the press.
#[derive(Clone, Copy, PartialEq)]
struct View {
    win: [u32; 2],
    /// The height that can be seen (less than the window's while the keyboard is up).
    seen: u32,
    scale: f64,
    ratio: f64,
}

impl View {
    fn now() -> Look<View> {
        let window = page::window()?;
        let win = page::size()?;
        let (seen, scale) = window.visual_viewport().map_or((win[1], 1.0), |view| {
            ((view.height() * view.scale()).round() as u32, view.scale())
        });
        Ok(View {
            win,
            seen,
            scale,
            ratio: window.device_pixel_ratio(),
        })
    }

    fn keyboard(&self) -> bool {
        self.seen + KEYBOARD_PX <= self.win[1]
    }

    /// What made `self` of `before`; `None` when it is the same window.
    fn change(&self, before: &View, types: bool) -> Option<SizeKind> {
        let turned = |[w, h]: [u32; 2]| w > h;
        if (self.scale - before.scale).abs() > 0.01 || (self.ratio - before.ratio).abs() > 0.001 {
            Some(SizeKind::Zoom)
        } else if self.win != before.win && turned(self.win) != turned(before.win) && !types {
            Some(SizeKind::Turn)
        } else if self.keyboard() != before.keyboard()
            || (types && self.win[0] == before.win[0] && self.win != before.win)
        {
            Some(SizeKind::Keyboard)
        } else if self.win != before.win {
            Some(SizeKind::Window)
        } else {
            None
        }
    }
}

thread_local! {
    /// When the page first and last changed since [`take_changes`].
    static CHANGED: Cell<Option<(f64, f64)>> = const { Cell::new(None) };
}

/// The first and the last change of the page since the last call.
pub(super) fn take_changes() -> Option<[f64; 2]> {
    let (first, last) = CHANGED.take()?;
    Some([first, last])
}

/// An observer that lives as long as the page and can be taken off.
fn observer(told: Closure<dyn FnMut(js_sys::Array)>) -> Look<MutationObserver> {
    let observer = MutationObserver::new(told.as_ref().unchecked_ref())?;
    told.forget();
    Ok(observer)
}

impl Watch {
    pub(super) fn new() -> Look<Watch> {
        // The page changes often: this keeps the time and nothing else.
        let changes = observer(Closure::new(|_| {
            let now = now_ms();
            let first = CHANGED.get().map_or(now, |(first, _)| first);
            CHANGED.set(Some((first, now)));
        }))?;
        Ok(Watch {
            down: None,
            label: None,
            holds: None,
            moved: None,
            pressed: None,
            went: None,
            popped: f64::MIN,
            own_step: f64::MIN,
            escaped: f64::MIN,
            arrow: f64::MIN,
            chord: None,
            filling: None,
            slider: None,
            layers: Vec::new(),
            boxes: Vec::new(),
            changes,
            watched: None,
            resized: None,
            view: View::now()?,
        })
    }

    /// When something here waits for the clock.
    pub(super) fn next_look(&self) -> Option<f64> {
        let read = |one: &Scroller| one.waits.map(|_| one.read + SCROLL_EVERY_MS);
        self.boxes
            .iter()
            .filter_map(read)
            .chain(self.watched)
            .chain(self.went.map(|(at, _)| at))
            .chain(self.resized.map(|at| at + SIZE_REST_MS))
            .min_by(f64::total_cmp)
    }

    /// The page was away: what the fingers and keys did before says nothing any more.
    pub(super) fn forget_input(&mut self) {
        self.down = None;
        self.label = None;
        self.holds = None;
        self.moved = None;
        self.pressed = None;
        self.chord = None;
        self.filling = None;
    }

    fn moved_by(&self, now: f64) -> Option<By> {
        let recent = self.moved.filter(|(_, t)| now - t <= MOVED_BY_MS);
        self.holds.or(recent.map(|(by, _)| by))
    }
}

impl Drop for Watch {
    /// The end of the log: the page is not watched any more.
    fn drop(&mut self) {
        self.changes.disconnect();
    }
}

/// What a listener does with an event.
type Heard = fn(&mut Log, f64, &Event) -> Look<()>;

/// At every level.
const POINTER: &[(&str, Heard)] = &[
    ("pointerdown", |log, now, ev| log.pointer_down(now, ev)),
    ("pointerup", |log, now, ev| log.pointer_up(now, ev)),
    ("pointercancel", |log, now, ev| log.pointer_cancel(now, ev)),
    ("touchend", |log, now, _| log.finger_up(now)),
    ("touchcancel", |log, now, _| log.finger_up(now)),
    ("wheel", |log, now, _| {
        log.watch.moved = Some((By::Mouse, now));
        Ok(())
    }),
    ("click", |log, now, ev| log.click(now, ev)),
    ("change", |log, now, ev| log.change(now, ev)),
    ("cancel", |log, now, ev| log.cancel(now, ev)),
    ("scroll", |log, now, ev| log.scroll(now, ev)),
    ("resize", |log, now, _| {
        log.watch.resized = Some(now);
        Ok(())
    }),
    ("popstate", |log, now, _| {
        log.popstate(now);
        Ok(())
    }),
    ("error", |log, now, ev| log.fault(now, ev)),
    ("unhandledrejection", |log, now, ev| log.fault(now, ev)),
    ("visibilitychange", |log, now, _| {
        if page::document()?.hidden() {
            log.hidden(now)
        } else {
            log.feed(now, Raw::Shown);
            Ok(())
        }
    }),
    ("pagehide", |log, now, _| log.leaves(now)),
    ("pageshow", |log, now, ev| {
        let kept = js_sys::Reflect::get(ev, &"persisted".into())?;
        if kept.is_truthy() {
            log.comes_back(now)
        } else {
            Ok(())
        }
    }),
];

/// Not at the level without keys.
const KEYBOARD: &[(&str, Heard)] = &[
    ("keydown", |log, now, ev| log.key_down(now, ev)),
    ("keyup", |log, now, _| {
        log.chord_ran(now);
        Ok(())
    }),
    ("input", |log, now, ev| log.input(now, ev)),
    ("copy", |log, now, ev| log.clip(now, ev, ClipKind::Copy)),
    ("paste", |log, now, ev| log.clip(now, ev, ClipKind::Paste)),
];

/// Puts the listeners and the observer of the layers on the page.
pub(super) fn listen(level: Level) -> Look<Vec<Ear>> {
    let window = page::window()?;
    let mut ears: Vec<Ear> = Vec::new();
    let mut on = |target: &web_sys::EventTarget, event: &'static str, heard: Heard| -> Look<()> {
        let off = capture_passive(target, event, move |ev| {
            if ev.is_trusted() {
                enter(|log, now| heard(log, now, &ev));
            }
        })?;
        ears.push(Box::new(off));
        Ok(())
    };
    let keyboard = if level == Level::NoKeys {
        &[]
    } else {
        KEYBOARD
    };
    for (event, heard) in POINTER.iter().chain(keyboard) {
        on(&window, event, *heard)?;
    }
    // The keyboard of a phone and a pinch change what is seen of the page, not the window.
    if let Some(view) = window.visual_viewport() {
        on(&view, "resize", |log, now, _| {
            log.watch.resized = Some(now);
            Ok(())
        })?;
    }
    // A dialog and a fold say nothing when they open: their attribute does.
    let layers = observer(Closure::new(|records: js_sys::Array| {
        enter(|log, now| log.layers_changed(now, &records));
    }))?;
    let what = web_sys::MutationObserverInit::new();
    what.set_attributes(true);
    what.set_attribute_filter(&js_sys::Array::of2(&"open".into(), &"hidden".into()));
    what.set_attribute_old_value(true);
    what.set_subtree(true);
    layers.observe_with_options(page::document()?.as_ref(), &what)?;
    ears.push(Box::new(move || layers.disconnect()));
    Ok(ears)
}

fn by_of(ev: &PointerEvent) -> By {
    match ev.pointer_type().as_str() {
        "touch" => By::Touch,
        "pen" => By::Pen,
        _ => By::Mouse,
    }
}

fn point_of(ev: &MouseEvent) -> (f64, f64) {
    (f64::from(ev.client_x()), f64::from(ev.client_y()))
}

impl Log {
    // ---- a press --------------------------------------------------------------------------------

    fn pointer_down(&mut self, now: f64, ev: &Event) -> Look<()> {
        let ev: &PointerEvent = ev.dyn_ref().ok_or(Over)?;
        let by = by_of(ev);
        if !ev.is_primary() {
            // A second finger: no press comes of the two.
            self.watch.down = None;
            return Ok(());
        }
        self.watch.label = None;
        self.watch.down = None;
        self.watch.holds = None;
        let Some(target) = target_of(ev) else {
            return Ok(());
        };
        if ev.button() != 0 {
            return Ok(());
        }
        // Beside a control it may be the scrollbar of a box.
        if by == By::Mouse
            && page::control_at(&target)?.is_none()
            && target.client_width() > 0
            && ev.offset_x() >= target.client_width()
        {
            self.watch.holds = Some(By::Mouse);
        }
        let quiet = page::is_quiet(&target)?;
        // A menu closes at the press outside it, before any click.
        let open = |k| self.watch.layers.iter().any(|layer| layer.k == k);
        let (menu, more) = (open(LayerKind::Menu), open(LayerKind::More));
        let outside = (menu || more) && target.closest(".menu, .nav-more")?.is_none();
        if outside && !quiet {
            self.feed(now, Raw::Cause(Cause::Outside));
        }
        self.watch.down = Some(Down {
            since: now,
            up: None,
            at: point_of(ev),
            by,
            target,
            quiet,
            used: false,
            closed: outside && menu,
        });
        Ok(())
    }

    fn pointer_up(&mut self, now: f64, ev: &Event) -> Look<()> {
        let ev: &PointerEvent = ev.dyn_ref().ok_or(Over)?;
        if self.watch.holds == Some(By::Mouse) {
            self.watch.holds = None;
        }
        if !ev.is_primary() {
            return Ok(());
        }
        let at = point_of(ev);
        self.held(now, Some(at))?;
        let Some(down) = &mut self.watch.down else {
            return Ok(());
        };
        down.up = Some(now);
        if down.used || down.quiet {
            return Ok(());
        }
        let (from, by) = (down.at, down.by);
        let target = down.target.clone();
        let way = (at.0 - from.0, at.1 - from.1);
        if way.0.abs() > RESTS_PX {
            let arrow = page::swiped(&target, way, now - down.since, by == By::Mouse)?;
            if let Some(arrow) = arrow {
                down.used = true;
                if !page::takes_no_press(&arrow)? {
                    self.press(now, &arrow, by, from, How::Swiped)?;
                }
                return Ok(());
            }
        }
        // The full-screen pictures close when a finger pulls them down.
        if by == By::Touch
            && way.1 > 2.0 * way.0.abs()
            && way.1 > RESTS_PX
            && target.closest(".photos-stage")?.is_some()
        {
            self.feed(now, Raw::Cause(Cause::Outside));
            return Ok(());
        }
        // A disabled button gets no click.
        if way.0.hypot(way.1) <= RESTS_PX
            && target.closest(":disabled")?.is_some()
            && let Some(el) = page::control_at(&target)?
        {
            if let Some(down) = &mut self.watch.down {
                down.used = true;
            }
            self.press(now, &el, by, from, How::Pressed)?;
        }
        Ok(())
    }

    /// The browser took the finger, to scroll with it or for its own menu.
    fn pointer_cancel(&mut self, now: f64, ev: &Event) -> Look<()> {
        let ev: &PointerEvent = ev.dyn_ref().ok_or(Over)?;
        self.held(now, None)?;
        let by = by_of(ev);
        if by != By::Mouse {
            self.watch.holds = Some(by);
        }
        self.watch.down = None;
        Ok(())
    }

    fn finger_up(&mut self, now: f64) -> Look<()> {
        if let Some(by) = self.watch.holds.take_if(|by| *by != By::Mouse) {
            // A flick goes on without the finger.
            self.watch.moved = Some((by, now));
        }
        Ok(())
    }

    /// A press that the button took while the finger was still down: its click is swallowed. Called
    /// before every fact that can come of it, and when the finger goes up at `up`.
    fn held(&mut self, now: f64, up: Option<(f64, f64)>) -> Look<()> {
        let Some(down) = &self.watch.down else {
            return Ok(());
        };
        let rests = up.is_none_or(|up| (up.0 - down.at.0).hypot(up.1 - down.at.1) <= RESTS_PX);
        if down.used || down.quiet || down.up.is_some() || !rests || now - down.since < HELD_MS {
            return Ok(());
        }
        let takes = if down.by == By::Mouse {
            ".hold-btn"
        } else {
            ".hold-btn, .long-press"
        };
        let Some(el) = down.target.closest(takes)? else {
            return Ok(());
        };
        let (by, at) = (down.by, down.at);
        if let Some(down) = &mut self.watch.down {
            down.used = true;
        }
        self.press(now, &el, by, at, How::Held)
    }

    fn click(&mut self, now: f64, ev: &Event) -> Look<()> {
        let ev: &MouseEvent = ev.dyn_ref().ok_or(Over)?;
        let Some(target) = target_of(ev) else {
            return Ok(());
        };
        self.layers_gone(now)?;
        let label = self.watch.label.take().filter(|l| now - l.t <= LABEL_MS);
        let down = self.watch.down.take();
        let quiet = page::is_quiet(&target)? || down.as_ref().is_some_and(|down| down.quiet);
        if let Some(label) = label
            && down.is_none()
            && target.matches("input, select, textarea")?
        {
            // The label's own click on its input: the same press.
            return match page::control_at(&target)?.filter(|_| !label.used && !quiet) {
                Some(el) => self.press(now, &el, label.by, label.at, How::Pressed),
                None => Ok(()),
            };
        }
        // The click of a key has no pointer before it and counts no clicks.
        let down =
            down.filter(|down| ev.detail() != 0 && down.up.is_none_or(|up| now - up <= CLICK_MS));
        let by = down.as_ref().map_or(By::Key, |down| down.by);
        if quiet
            || down.as_ref().is_some_and(|down| down.used)
            || by == By::Key
                && (self.level == Level::NoKeys || now - self.watch.arrow <= MOVED_BY_MS)
        {
            return Ok(());
        }
        let at = down.as_ref().map(|down| down.at);
        if target.matches("dialog.sheet")? {
            // Its backdrop. A press that began inside marked a text.
            if down.is_some_and(|down| down.target == target) {
                self.feed(now, Raw::Cause(Cause::Outside));
            }
            return Ok(());
        }
        let el = page::control_at(&target)?;
        if let Some(near) = target
            .closest("label:not(:has(input:disabled))")?
            .filter(|_| !target.has_type::<HtmlInputElement>())
        {
            self.watch.label = Some(Labelled {
                t: now,
                by,
                at: at.unwrap_or_default(),
                used: el.is_some(),
            });
            if el.is_none() && near.matches("[for], label:has(input, select, textarea)")? {
                return Ok(());
            }
        }
        if let Some(el) = el {
            let at = at.unwrap_or_else(|| page::middle(&el));
            return self.press(now, &el, by, at, How::Pressed);
        }
        let Some(down) = down else {
            return Ok(());
        };
        if down.closed || page::is_field(&target)? || page::has_selection()? {
            return Ok(());
        }
        let spot = page::spot(&target)?;
        let win = self.watch.view.win.map(f64::from);
        let miss = Raw::Miss {
            at: spot.place.lay(page::lay(&target, &spot)?),
            x: down.at.0 / win[0] * 100.0,
            y: down.at.1 / win[1] * 100.0,
            by,
        };
        self.watch.pressed = None;
        self.feed(now, miss);
        Ok(())
    }

    /// Writes a press on the control `el`, and what it says about what follows.
    fn press(&mut self, now: f64, el: &Element, by: By, (x, y): (f64, f64), how: How) -> Look<()> {
        let spot = page::spot(el)?;
        let (k, at) = page::control(el, &spot)?;
        let off = page::takes_no_press(el)?;
        let field = page::edit_kind(k).is_some_and(|_| k != Kind::File);
        let win = self.watch.view.win.map(f64::from);
        let press = Raw::Press {
            at,
            k,
            v: page::variant(el, k)?,
            i: if field { None } else { page::icon_of(el)? },
            u: page::mark_of(el),
            x: x / win[0] * 100.0,
            y: y / win[1] * 100.0,
            deep: page::deep(el, &spot, y, win[1])?,
            by,
            off,
            held: how == How::Held,
            swipe: how == How::Swiped,
        };
        self.feed(now, press);
        self.watch_changes(now)?;
        if off {
            return Ok(());
        }
        let leads = match spot.zone {
            Zone::Bar | Zone::Side => GoHow::Tab,
            Zone::More => GoHow::More,
            _ if el.closest("a")?.is_some() => GoHow::Link,
            _ => GoHow::Code,
        };
        self.watch.pressed = Some((leads, now));
        if page::is_close_button(el)? {
            self.feed(now, Raw::Cause(Cause::Button));
        }
        // Its number is no field: nothing but the press tells that it moved.
        if k == Kind::Stepper {
            let set = Raw::Set {
                at,
                k,
                u: None,
                to: None,
                of: None,
            };
            self.feed(now, set);
        }
        Ok(())
    }

    /// Watches the page for what the press changes, and on for the next one.
    fn watch_changes(&mut self, now: f64) -> Look<()> {
        let watch = &mut self.watch;
        if watch.watched.is_none() {
            let what = web_sys::MutationObserverInit::new();
            what.set_attributes(true);
            what.set_child_list(true);
            what.set_character_data(true);
            what.set_subtree(true);
            watch
                .changes
                .observe_with_options(page::document()?.as_ref(), &what)?;
        }
        watch.watched = Some(now + WATCHED_MS);
        Ok(())
    }

    // ---- a change -------------------------------------------------------------------------------

    fn change(&mut self, now: f64, ev: &Event) -> Look<()> {
        self.held(now, None)?;
        let Some(target) = target_of(ev) else {
            return Ok(());
        };
        let Some(el) = page::control_at(&target)? else {
            return Ok(());
        };
        if page::is_quiet(&target)? {
            return Ok(());
        }
        let spot = page::spot(&el)?;
        let (k, at) = page::control(&el, &spot)?;
        let u = page::mark_of(&el);
        if let Some(kind) = page::edit_kind(k) {
            let since = self
                .watch
                .filling
                .take()
                .filter(|(field, _)| *field == target);
            if self.level != Level::NoKeys {
                let ms = since.map(|(_, since)| now - since);
                self.feed(now, Raw::Edited { at, k: kind, u, ms });
            }
            return Ok(());
        }
        let (to, of) = page::position(&target)?;
        self.feed(now, Raw::Set { at, k, u, to, of });
        Ok(())
    }

    /// A field is typed into: only since when. A slider moves.
    fn input(&mut self, now: f64, ev: &Event) -> Look<()> {
        let Some(target) = target_of(ev) else {
            return Ok(());
        };
        if !target.matches("input[type=range]")? {
            if self
                .watch
                .filling
                .as_ref()
                .is_none_or(|(el, _)| *el != target)
            {
                self.watch.filling = Some((target, now));
            }
            return Ok(());
        }
        let known = self.watch.slider.as_ref().filter(|(el, _)| *el == target);
        let at = match known {
            Some((_, at)) => *at,
            None => {
                if page::is_quiet(&target)? {
                    return Ok(());
                }
                let at = page::control(&target, &page::spot(&target)?)?.1;
                self.watch.slider = Some((target.clone(), at));
                at
            }
        };
        let (to, of) = page::position(&target)?;
        let set = Raw::Set {
            at,
            k: Kind::Slider,
            u: None,
            to,
            of,
        };
        self.feed(now, set);
        Ok(())
    }

    // ---- layers ---------------------------------------------------------------------------------

    /// A phone's back gesture asks a dialog to close, as Escape does. Without keys the two cannot be
    /// told apart, so it says nothing.
    fn cancel(&mut self, now: f64, ev: &Event) -> Look<()> {
        let dialog = target_of(ev).is_some_and(|el| el.has_type::<web_sys::HtmlDialogElement>());
        if dialog && self.level != Level::NoKeys && now - self.watch.escaped > MOVED_BY_MS {
            self.feed(now, Raw::Cause(Cause::Back));
        }
        Ok(())
    }

    fn popstate(&mut self, now: f64) {
        if now - self.watch.own_step <= OWN_STEP_MS {
            // The kit takes back the history entry of a layer that has just closed.
            self.watch.own_step = f64::MIN;
            return;
        }
        self.watch.popped = now;
        self.arrive();
        if !self.watch.layers.is_empty() {
            self.feed(now, Raw::Cause(Cause::Back));
        }
    }

    fn layers_changed(&mut self, now: f64, records: &js_sys::Array) -> Look<()> {
        for record in records.iter() {
            let record: web_sys::MutationRecord = record.dyn_into()?;
            let el = record.target().and_then(|el| el.dyn_into::<Element>().ok());
            if let Some(el) = el
                && let Some(k) = page::layer_kind(&el)?
            {
                // `hidden` opens and closes a menu only: an app hides closed folds and dialogs with
                // it (a filter), and those did not close.
                let hides = record
                    .attribute_name()
                    .is_some_and(|which| which == "hidden");
                if hides == (k == LayerKind::Menu) {
                    // It was open before this change: `open` stood there, `hidden` did not.
                    let was_open = record.old_value().is_some() != hides;
                    self.layer_changed(now, el, k, was_open)?;
                }
            }
        }
        Ok(())
    }

    fn layer_changed(&mut self, now: f64, el: Element, k: LayerKind, was_open: bool) -> Look<()> {
        let known = self.watch.layers.iter().position(|layer| layer.el == el);
        match (page::is_open(&el, k), known) {
            (true, None) => {
                if page::is_quiet(&el)? {
                    return Ok(());
                }
                self.held(now, None)?;
                let at = page::layer_place(&el, k)?;
                let u = page::mark_of(&el);
                self.watch.layers.push(Layer { el, at, k });
                let from = None;
                self.feed(now, Raw::Opened { at, k, u, from });
            }
            (false, Some(known)) => {
                self.held(now, None)?;
                let layer = self.watch.layers.remove(known);
                self.closed(now, &layer);
            }
            // It was open before the log began.
            (false, None) if was_open && !page::is_quiet(&el)? => {
                let at = page::layer_place(&el, k)?;
                self.closed(now, &Layer { el, at, k });
            }
            _ => {}
        }
        Ok(())
    }

    fn closed(&mut self, now: f64, layer: &Layer) {
        // Only these have a history entry that the kit takes back itself; after a fold or More a
        // step back is the person's.
        let steps = matches!(
            layer.k,
            LayerKind::Sheet | LayerKind::Menu | LayerKind::Viewer
        );
        if steps && now - self.watch.popped > OWN_STEP_MS {
            self.watch.own_step = now;
        }
        let (at, k) = (layer.at, layer.k);
        self.feed(now, Raw::Closed { at, k });
    }

    /// A layer that was taken out of the page while it was open has closed.
    fn layers_gone(&mut self, now: f64) -> Look<()> {
        while let Some(gone) = self
            .watch
            .layers
            .iter()
            .position(|layer| !layer.el.is_connected())
        {
            let layer = self.watch.layers.remove(gone);
            self.closed(now, &layer);
        }
        Ok(())
    }

    // ---- another page ---------------------------------------------------------------------------

    /// The app shows another page.
    pub(super) fn went(&mut self, now: f64, to: Route) -> Look<()> {
        self.held(now, None)?;
        self.arrive();
        // The router hears `popstate` before the log does: the browser calls the listeners of the
        // window in the order they were added. So this waits until that event is over.
        self.watch.went = Some((now, to));
        self.watch.boxes.clear();
        self.watch.slider = None;
        self.begin.page = to;
        Ok(())
    }

    /// Writes the page that was gone to, once it is known how.
    pub(super) fn arrive(&mut self) {
        let Some((now, to)) = self.watch.went.take() else {
            return;
        };
        let popped = self.watch.popped;
        let pressed = self.watch.pressed.take();
        let how = match pressed.filter(|(_, t)| now - t <= WENT_MS && *t > popped) {
            Some((how, _)) => how,
            None if now - popped <= WENT_MS => GoHow::Back,
            None => GoHow::Code,
        };
        self.watch.popped = f64::MIN;
        self.feed(now, Raw::Went { to, how });
    }

    // ---- scrolling ------------------------------------------------------------------------------

    fn scroll(&mut self, now: f64, ev: &Event) -> Look<()> {
        let el = target_of(ev);
        let by = self.watch.moved_by(now);
        let known = self.watch.boxes.iter().position(|one| one.el == el);
        let at = match known {
            Some(at) => at,
            None => {
                let at = match &el {
                    None => Some(Place::zone(Zone::Main, 0)),
                    // A field scrolls with what is typed into it.
                    Some(el) if page::is_quiet(el)? || page::is_field(el)? => None,
                    Some(el) => Some(page::spot(el)?.place),
                };
                let turn = self.box_is_new(now, at)?;
                if self.watch.boxes.len() == BOXES {
                    self.watch.boxes.remove(0);
                }
                self.watch.boxes.push(Scroller {
                    el,
                    at,
                    read: f64::MIN,
                    waits: turn.then_some(None),
                });
                let new = self.watch.boxes.len() - 1;
                if turn {
                    return self.read_box(now, new);
                }
                new
            }
        };
        let one = &mut self.watch.boxes[at];
        if one.at.is_none() {
            return Ok(());
        }
        // Whoever moved it first keeps it until it is read.
        one.waits = Some(one.waits.flatten().or(by));
        if now - one.read >= SCROLL_EVERY_MS {
            self.read_box(now, at)?;
        }
        Ok(())
    }

    /// Two boxes in one place take turns: each begins where it stands, not where the other was.
    /// Whether another living box had the place.
    fn box_is_new(&mut self, now: f64, at: Option<Place>) -> Look<bool> {
        let other = self.watch.boxes.iter().position(|one| one.at == at);
        let Some(other) = other.filter(|_| at.is_some()) else {
            return Ok(false);
        };
        if self.watch.boxes[other].waits.is_some() {
            self.read_box(now, other)?;
        }
        let other = self.watch.boxes.remove(other).el;
        Ok(other.is_none_or(|other| other.is_connected()))
    }

    /// Reads where a box stands.
    fn read_box(&mut self, now: f64, at: usize) -> Look<()> {
        let one = &mut self.watch.boxes[at];
        one.read = now;
        let by = one.waits.take().flatten();
        let (el, at) = (one.el.clone(), one.at);
        let el = match el {
            Some(el) => Some(el),
            None => page::document()?.scrolling_element(),
        };
        if let (Some(el), Some(at)) = (el, at) {
            let raw = Raw::Scrolled {
                at,
                top: f64::from(el.scroll_top()),
                view: f64::from(el.client_height()),
                full: f64::from(el.scroll_height()),
                by,
            };
            self.feed(now, raw);
        }
        Ok(())
    }

    // ---- the keyboard ---------------------------------------------------------------------------

    fn key_down(&mut self, now: f64, ev: &Event) -> Look<()> {
        self.chord_ran(now);
        let ev: &KeyboardEvent = ev.dyn_ref().ok_or(Over)?;
        let Some(target) = target_of(ev) else {
            return Ok(());
        };
        self.watch.label = None;
        let key = ev.key();
        // Kept also from a quiet field, and it writes no line: the dialog around it asks to close
        // next, and that is no back gesture then.
        if key == "Escape" {
            self.watch.escaped = now;
        }
        if page::is_quiet(&target)? {
            return Ok(());
        }
        if key == "Escape" && !self.watch.layers.is_empty() {
            self.feed(now, Raw::Cause(Cause::Escape));
        }
        let arrow = key.starts_with("Arrow");
        if arrow {
            self.watch.arrow = now;
        }
        if typing(ev) || ev.is_composing() {
            return Ok(());
        }
        self.watch.moved = Some((By::Key, now));
        if ev.repeat() {
            return Ok(());
        }
        let key = match key.as_str() {
            "Tab" => Key::Tab,
            "Escape" => Key::Escape,
            _ if arrow => Key::Arrow,
            // They press what has the focus.
            "Enter" | " " => return Ok(()),
            _ => {
                self.watch.chord = Some(ev.clone());
                return Ok(());
            }
        };
        self.feed(now, Raw::Key(key));
        Ok(())
    }

    /// An app takes the keys it knows; whether it took the last one is known once the page had it.
    fn chord_ran(&mut self, now: f64) {
        if self
            .watch
            .chord
            .take()
            .is_some_and(|ev| ev.default_prevented())
        {
            self.feed(now, Raw::Key(Key::Shortcut));
        }
    }

    /// Something was copied or pasted at a place. The clipboard is not asked.
    fn clip(&mut self, now: f64, ev: &Event, k: ClipKind) -> Look<()> {
        let Some(target) = target_of(ev) else {
            return Ok(());
        };
        if page::is_quiet(&target)? {
            return Ok(());
        }
        let el = page::control_at(&target)?;
        let spot = page::spot(el.as_ref().unwrap_or(&target))?;
        let at = match &el {
            Some(el) => page::control(el, &spot)?.1,
            None => spot.place,
        };
        self.feed(now, Raw::Clip { at, k });
        Ok(())
    }

    // ---- the rest -------------------------------------------------------------------------------

    fn fault(&mut self, now: f64, ev: &Event) -> Look<()> {
        if let Some(kind) = page::fault_of(ev) {
            self.feed(now, Raw::Fault(kind));
        }
        Ok(())
    }

    /// What a widget tells.
    pub(super) fn told(&mut self, now: f64, told: Told, el: Option<Element>) -> Look<()> {
        if let Some(el) = &el
            && page::is_quiet(el)?
        {
            return Ok(());
        }
        // What has no element of its own is a toast; a wait without one is the page's.
        let at = |none: Zone| -> Look<Place> {
            match &el {
                Some(el) => Ok(page::spot(el)?.place),
                None => Ok(Place::zone(none, 0)),
            }
        };
        let raw = match told {
            Told::Note(k) => Raw::Noted {
                at: at(Zone::Toast)?,
                k,
            },
            Told::Waits(wait, k) => {
                self.held(now, None)?;
                Raw::Waits {
                    id: wait,
                    at: at(Zone::Main)?,
                    k,
                }
            }
            Told::Waited(wait) => Raw::Waited { id: wait },
        };
        self.feed(now, raw);
        Ok(())
    }

    /// The window rested in a new size.
    fn sized(&mut self, now: f64) -> Look<()> {
        let types = page::types_now()?;
        if types && self.level == Level::NoKeys {
            // The keyboard of a phone comes with the typing.
            return Ok(());
        }
        let view = View::now()?;
        if let Some(k) = view.change(&self.watch.view, types) {
            let win = if view.keyboard() {
                [view.win[0], view.seen]
            } else {
                view.win
            };
            self.feed(now, Raw::Sized { win, k });
        }
        self.watch.view = view;
        Ok(())
    }

    /// What waited for the clock.
    pub(super) fn look(&mut self, now: f64) -> Look<()> {
        self.arrive();
        self.chord_ran(now);
        self.layers_gone(now)?;
        let due = |one: &Scroller| one.waits.is_some() && now - one.read >= SCROLL_EVERY_MS;
        while let Some(at) = self.watch.boxes.iter().position(due) {
            self.read_box(now, at)?;
        }
        if self
            .watch
            .resized
            .is_some_and(|at| now - at >= SIZE_REST_MS)
        {
            self.watch.resized = None;
            self.sized(now)?;
        }
        if self.watch.watched.is_some_and(|until| until <= now) {
            self.watch.watched = None;
            self.watch.changes.disconnect();
        }
        Ok(())
    }
}

/// How a control was pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum How {
    Pressed,
    Held,
    Swiped,
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHONE: View = View {
        win: [412, 780],
        seen: 780,
        scale: 1.0,
        ratio: 2.6,
    };

    #[test]
    fn a_new_size_has_its_reason() {
        let to = |view: View, types| view.change(&PHONE, types);
        assert_eq!(to(PHONE, false), None);
        let up = View { seen: 460, ..PHONE };
        assert_eq!(to(up, true), Some(SizeKind::Keyboard));
        assert_eq!(PHONE.change(&up, false), Some(SizeKind::Keyboard));
        // A browser that makes the window itself lower for the keyboard.
        let lower = View {
            win: [412, 400],
            seen: 400,
            ..PHONE
        };
        assert_eq!(to(lower, true), Some(SizeKind::Keyboard));
        let turned = View {
            win: [780, 412],
            seen: 412,
            ..PHONE
        };
        assert_eq!(to(turned, false), Some(SizeKind::Turn));
        let near = View {
            scale: 2.0,
            ..PHONE
        };
        assert_eq!(to(near, false), Some(SizeKind::Zoom));
        let wide = View {
            win: [500, 780],
            ..PHONE
        };
        assert_eq!(to(wide, false), Some(SizeKind::Window));
    }

    #[test]
    fn without_keys_none_of_the_keyboard_s_events_is_heard() {
        let keys = ["keydown", "keyup", "beforeinput", "input", "copy", "paste"];
        assert!(POINTER.iter().all(|(event, _)| !keys.contains(event)));
        assert!(KEYBOARD.iter().all(|(event, _)| keys.contains(event)));
    }
}

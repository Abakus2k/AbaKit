//! A button that acts only after it was held (0.10.0): for what must not happen by a stray touch.
//!
//! Markup: docs/markup-contract.md, section 5h, and the fixtures `press/hold-button*`. It needs a
//! script, so there is no maud twin; a server-rendered page asks on a page of its own.
//!
//! - A finger, the mouse, Space or Enter held for `hold_ms` runs `on_hold`; a bar on the button
//!   shows how far it is. Letting go, leaving the button, a second finger, Escape, a scroll that
//!   moves the button, losing the focus, a tab in the background, a new label and switching the
//!   button off end it, and nothing happens. The hint under the button says how long to hold, and
//!   stands out after a press that was too short.
//! - With `confirm` holding is the first step only: a sheet then names the effect and asks.
//! - A click without a press (a screen reader, a voice or switch control) cannot be held, so it
//!   opens the same sheet, also without `confirm`.
//! - `on_start` runs when a hold begins, `on_release` when it ended without acting (0.11.0). After
//!   every `on_start` comes exactly one `on_hold` or exactly one `on_release`, also when the button
//!   is taken out of the page. A sheet belongs to its hold: it is open, so the hold is not over.
//! - `hold_key` is a key that holds the button from anywhere on the page (0.11.0). It ends when
//!   the key goes up, on Escape, and when the window loses the focus or the tab goes to the
//!   background; the pointer, the focus and a scroll do not touch it.
//! - `gap_ms` lets go for a moment without ending the hold (0.11.0): the time stands still.
//!
//! All of it is one [`Phase`] in [`Hold`]: whoever takes it out of a hold ([`Hold::over`]) runs the
//! one callback that is due.

use std::time::Duration;

use leptos::ev;
use leptos::leptos_dom::helpers::TimeoutHandle;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use aba_core::fill;
use aba_core::format::number;

use super::button::{ButtonKind, ButtonSize};
use super::common::{class_attr, join_class};
use crate::flows::keys::{HeldKey, sheet_open, spend, typing, watch_spent_keys};
use crate::icon::{Icon, icon as draw};
use crate::lang::{Texts, lang, texts};
use crate::sheet::ConfirmSheet;
use crate::util::{
    after, after_cancellable, capture, document_of_page, in_browser, is_off, monotonic_ms, uid,
};

/// How long the hint stands out after a press that was too short.
const HINT_MS: u64 = 3000;
/// How far outside the button a held pointer may be, in CSS pixels.
const EDGE_PX: f64 = 8.0;
/// How far a scroll may move the button under a hold, in CSS pixels.
const MOVED_PX: f64 = 1.0;
/// A page that was busy when the time was up may not have heard of a release yet: later than this,
/// in milliseconds, what waits is heard first.
const LATE_MS: f64 = 50.0;

/// The time to hold: at least a fifth of a second (less is a click), at most ten seconds.
fn hold_time(ms: u32) -> u32 {
    ms.clamp(200, 10_000)
}

/// `1 s`, `1.5 s`.
fn seconds(lang: aba_core::Lang, ms: u32) -> String {
    let digits = u8::from(!ms.is_multiple_of(1000));
    format!("{} s", number(lang, f64::from(ms) / 1000.0, digits))
}

/// The value of `aria-keyshortcuts` for the key at the place `code`.
fn key_value(code: &str) -> &str {
    match code {
        "NumpadEnter" => "Enter",
        _ => ["Key", "Digit", "Numpad"]
            .iter()
            .find_map(|kind| code.strip_prefix(kind).filter(|k| k.len() == 1))
            .unwrap_or(code),
    }
}

/// What the hint calls the key at the place `code`: `E` for `KeyE`.
fn key_name(code: &str, t: &Texts) -> String {
    match key_value(code) {
        "Space" => t.flows.key_space.to_string(),
        "Enter" => t.flows.key_enter.to_string(),
        key => key.to_string(),
    }
}

/// How long something was held, without the time it was let go in between.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Count {
    before: f64,
    since: Option<f64>,
}

impl Count {
    fn from(now: f64) -> Count {
        Count {
            before: 0.0,
            since: Some(now),
        }
    }

    fn total(self, now: f64) -> f64 {
        self.before + self.since.map_or(0.0, |since| (now - since).max(0.0))
    }

    fn stand(&mut self, now: f64) {
        *self = Count {
            before: self.total(now),
            since: None,
        };
    }

    fn go_on(&mut self, now: f64) {
        self.stand(now);
        self.since = Some(now);
    }
}

/// What holds the button.
#[derive(Debug, Clone, PartialEq)]
enum By {
    /// A finger or the mouse, by its pointer id.
    Pointer(i32),
    /// Space or Enter on the button.
    Key(HeldKey),
    /// The page-wide key.
    PageKey(HeldKey),
}

impl By {
    /// Whether `next` is the same hand again (a finger gets a new id each time).
    fn again(&self, next: &By) -> bool {
        match (self, next) {
            (By::Pointer(_), By::Pointer(_)) => true,
            (By::Key(a), By::Key(b)) | (By::PageKey(a), By::PageKey(b)) => a.is(b),
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Phase {
    Idle,
    Held(By),
    /// Let go a moment ago, within `gap_ms`.
    Gap(By),
    /// The sheet asks.
    Asking,
}

struct State {
    phase: Phase,
    /// Of the hold, or for a click without a press of the sheet.
    count: Count,
    timer: Option<TimeoutHandle>,
    /// Counts the timers, so a stale one does nothing.
    turn: u32,
    /// When the timer is due.
    due: f64,
    /// Where the pointer is, in the window.
    at: (f64, f64),
    /// Where the button was when the hold began.
    place: (f64, f64),
    /// A second pointer that ended a hold: its own press starts none.
    second: Option<i32>,
    /// How many sheets that do not hold the button were open when the hold began.
    sheets: u32,
}

#[derive(Clone, Copy)]
struct Hold {
    state: StoredValue<State>,
    node: NodeRef<leptos::html::Button>,
    bar: NodeRef<leptos::html::Span>,
    holding: RwSignal<bool>,
    waiting: RwSignal<bool>,
    asking: RwSignal<bool>,
    /// The number of the press that was too short; 0 for none.
    short: RwSignal<u32>,
    presses: StoredValue<u32>,
    off: Signal<bool>,
    confirm: Signal<Option<String>>,
    ms: u32,
    gap: u32,
    on_start: Option<Callback<()>>,
    on_hold: Callback<()>,
    on_release: Option<Callback<Duration>>,
}

impl Hold {
    fn phase(self) -> Phase {
        self.state
            .try_with_value(|s| s.phase.clone())
            .unwrap_or(Phase::Idle)
    }

    /// Held, or let go within the gap.
    fn held_by(self) -> Option<By> {
        match self.phase() {
            Phase::Held(by) | Phase::Gap(by) => Some(by),
            _ => None,
        }
    }

    fn is_off(self) -> bool {
        self.off.try_get_untracked().unwrap_or(true)
            || self
                .node
                .try_get_untracked()
                .flatten()
                .is_none_or(|node| is_off(&node))
    }

    /// How many open sheets do not hold the button: one more than at the start, and a sheet came
    /// over it during the hold.
    fn sheets_over(self) -> u32 {
        let node = self.node.try_get_untracked().flatten();
        let open = document_of_page().and_then(|d| d.query_selector_all("dialog[open]").ok());
        let (Some(node), Some(open)) = (node, open) else {
            return 0;
        };
        (0..open.length())
            .filter_map(|i| open.get(i))
            .filter(|sheet| !sheet.contains(Some(&node)))
            .count() as u32
    }

    fn rect(self) -> Option<web_sys::DomRect> {
        let node = self.node.try_get_untracked().flatten()?;
        Some(node.get_bounding_client_rect())
    }

    /// Whether the point is outside the button and the edge around it.
    fn outside(self, (x, y): (f64, f64)) -> bool {
        self.rect().is_none_or(|r| {
            x < r.left() - EDGE_PX
                || x > r.right() + EDGE_PX
                || y < r.top() - EDGE_PX
                || y > r.bottom() + EDGE_PX
        })
    }

    fn style(self, name: &str, value: &str) {
        if let Some(bar) = self.bar.try_get_untracked().flatten() {
            let _ = web_sys::HtmlElement::style(&bar).set_property(name, value);
        }
    }

    /// Runs `then` in `ms`, unless the phase changes before.
    fn arm(self, ms: f64, then: fn(Hold)) {
        let turn = self.disarm();
        let timer = after_cancellable(ms, move || {
            if self.state.try_with_value(|s| s.turn) == Some(turn) {
                then(self);
            }
        });
        self.state.try_update_value(|s| {
            s.timer = timer;
            s.due = monotonic_ms() + ms;
        });
    }

    fn disarm(self) -> u32 {
        let (turn, timer) = self
            .state
            .try_update_value(|s| {
                s.turn = s.turn.wrapping_add(1);
                (s.turn, s.timer.take())
            })
            .unwrap_or_default();
        if let Some(timer) = timer {
            timer.clear();
        }
        turn
    }

    /// The bar runs from where it is to its end in `left` milliseconds.
    fn run_for(self, left: f64) {
        self.style("--hold-time", &format!("{}ms", left.ceil()));
        self.waiting.set(false);
        self.arm(left, Hold::time_up);
    }

    /// A press: it begins a hold, or takes up the one that was let go within the gap.
    fn press(self, by: By, at: (f64, f64)) -> bool {
        if self.is_off() {
            return false;
        }
        let now = monotonic_ms();
        let place = self.rect().map(|r| (r.left(), r.top()));
        let sheets = self.sheets_over();
        let begun = self.state.try_update_value(|s| {
            let new = match &s.phase {
                Phase::Idle => true,
                Phase::Gap(before) if before.again(&by) => false,
                _ => return None,
            };
            if new {
                s.sheets = sheets;
                s.count = Count::from(now);
            } else {
                s.count.go_on(now);
            }
            s.phase = Phase::Held(by);
            s.at = at;
            s.place = place.unwrap_or_default();
            Some((new, s.count.total(now)))
        });
        let Some((new, held)) = begun.flatten() else {
            return false;
        };
        self.run_for((f64::from(self.ms) - held).max(0.0));
        if new {
            self.presses.update_value(|n| *n += 1);
            self.short.set(0);
            self.holding.set(true);
            if let Some(on_start) = self.on_start {
                on_start.run(());
            }
        }
        true
    }

    /// The hand that holds the button let go: the end of the hold, or the start of the gap.
    fn let_go(self) {
        if self.gap == 0 || self.is_off() {
            self.end();
            return;
        }
        let now = monotonic_ms();
        let held = self.state.try_update_value(|s| {
            let Phase::Held(by) = &s.phase else {
                return None;
            };
            s.phase = Phase::Gap(by.clone());
            s.count.stand(now);
            Some(s.count.total(now))
        });
        if let Some(held) = held.flatten() {
            let part = (held / f64::from(self.ms)).clamp(0.0, 1.0);
            self.style("--hold-part", &format!("{part:.4}"));
            self.waiting.set(true);
            self.arm(f64::from(self.gap), Hold::end);
        }
    }

    fn time_up(self) {
        let (due, now) = (
            self.state.try_with_value(|s| s.due).unwrap_or_default(),
            monotonic_ms(),
        );
        if now - due > LATE_MS {
            self.arm(LATE_MS / 2.0, Hold::act);
        } else {
            self.act();
        }
    }

    /// The time is up: the hold acts, or the sheet asks.
    fn act(self) {
        let Phase::Held(by) = self.phase() else {
            return;
        };
        let (at, sheets) = self.state.with_value(|s| (s.at, s.sheets));
        if self.is_off()
            || self.sheets_over() > sheets
            || (matches!(by, By::Pointer(_)) && self.outside(at))
        {
            self.end();
        } else if self.confirm.get_untracked().is_some() {
            self.disarm();
            self.state.update_value(|s| {
                s.count.stand(monotonic_ms());
                s.phase = Phase::Asking;
            });
            self.holding.set(false);
            self.asking.set(true);
        } else if self.over().is_some() {
            self.on_hold.run(());
        }
    }

    /// A click that was not a press: the sheet asks.
    fn ask(self) {
        if self.is_off() || self.phase() != Phase::Idle {
            return;
        }
        self.state.update_value(|s| {
            s.phase = Phase::Asking;
            s.count = Count::from(monotonic_ms());
        });
        self.asking.set(true);
        if let Some(on_start) = self.on_start {
            on_start.run(());
        }
    }

    /// The sheet was answered with yes.
    fn yes(self) {
        if self.phase() == Phase::Asking && !self.is_off() && self.over().is_some() {
            self.asking.set(false);
            self.on_hold.run(());
        } else {
            self.end();
        }
    }

    /// Takes the button out of whatever hold it is in, and says how long that was. Only the first
    /// to ask gets an answer: that is what keeps it to one callback for each start.
    fn over(self) -> Option<f64> {
        let now = monotonic_ms();
        let held = self.state.try_update_value(|s| {
            let before = std::mem::replace(&mut s.phase, Phase::Idle);
            (before != Phase::Idle).then(|| s.count.total(now))
        });
        let held = held.flatten()?;
        self.disarm();
        self.holding.try_set(false);
        self.waiting.try_set(false);
        Some(held)
    }

    /// Ends the hold, or closes its sheet, without acting.
    fn end(self) {
        let was_held = self.held_by().is_some();
        let Some(held) = self.over() else {
            return;
        };
        if self.asking.try_get_untracked() == Some(true) {
            self.asking.try_set(false);
        }
        if was_held {
            self.show_hint();
        }
        if let Some(on_release) = self.on_release {
            on_release.try_run(Duration::from_secs_f64(held.max(0.0) / 1000.0));
        }
    }

    fn show_hint(self) {
        let press = self.presses.try_get_value().unwrap_or_default();
        self.short.try_set(press);
        after(HINT_MS, move || {
            if self.short.try_get_untracked() == Some(press) {
                self.short.set(0);
            }
        });
    }

    // ---- what happens on the page ----

    /// Every key, before the page sees it.
    fn key_down(self, ev: &web_sys::KeyboardEvent, page_key: MaybeProp<String>) {
        if ev.key() == "Escape" && self.held_by().is_some() {
            // Ends the hold and nothing else: not the sheet around it, no shortcut of the page.
            spend(ev, true);
            self.end();
            return;
        }
        let named = page_key
            .try_get_untracked()
            .flatten()
            .is_some_and(|code| !code.is_empty() && code == ev.code());
        if !named
            || ev.repeat()
            || ev.ctrl_key()
            || ev.alt_key()
            || ev.meta_key()
            || typing(ev)
            || sheet_open()
            || self.is_out_of_reach()
        {
            return;
        }
        if self.press(By::PageKey(HeldKey::of(ev)), (0.0, 0.0)) {
            spend(ev, false);
        }
    }

    /// Not shown, or in a part of the page that takes no input: no key from elsewhere holds it.
    fn is_out_of_reach(self) -> bool {
        self.node.try_get_untracked().flatten().is_none_or(|node| {
            let unseen = web_sys::window()
                .and_then(|w| w.get_computed_style(&node).ok().flatten())
                .and_then(|style| style.get_property_value("visibility").ok())
                .is_some_and(|visibility| visibility != "visible" && !visibility.is_empty());
            unseen
                || (node.offset_width() == 0 && node.offset_height() == 0)
                || node.closest("[inert]").ok().flatten().is_some()
        })
    }

    fn key_up(self, ev: &web_sys::KeyboardEvent) {
        if let Phase::Held(By::Key(key) | By::PageKey(key)) = self.phase()
            && key.is(&HeldKey::of(ev))
        {
            self.let_go();
        }
    }

    /// A pointer goes down somewhere on the page.
    fn pointer_down_anywhere(self, ev: &web_sys::PointerEvent) {
        let ends = match self.phase() {
            Phase::Held(By::Pointer(id)) => id != ev.pointer_id(),
            Phase::Gap(By::Pointer(_)) => {
                let target = ev.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
                let node = self.node.try_get_untracked().flatten();
                !node.is_some_and(|node| node.contains(target.as_ref()))
            }
            _ => false,
        };
        self.state
            .try_update_value(|s| s.second = ends.then(|| ev.pointer_id()));
        if ends {
            self.end();
        }
    }

    fn pointer_down(self, ev: &web_sys::PointerEvent) {
        let id = ev.pointer_id();
        if !ev.is_primary() || ev.button() != 0 || self.state.with_value(|s| s.second) == Some(id) {
            return;
        }
        // The moves outside the button come here too, so leaving it is seen.
        if let Some(node) = self.node.get_untracked() {
            let _ = node.set_pointer_capture(id);
        }
        self.press(By::Pointer(id), point(ev));
    }

    fn pointer_move(self, ev: &web_sys::PointerEvent) {
        let Phase::Held(By::Pointer(id)) = self.phase() else {
            return;
        };
        if self.outside(point(ev)) {
            self.end();
        } else if id == ev.pointer_id() {
            self.state.update_value(|s| s.at = point(ev));
            // With a second mouse button down, letting go of the first one is only a move.
            if ev.buttons() & 1 == 0 {
                self.let_go();
            }
        }
    }

    fn pointer_up(self, ev: &web_sys::PointerEvent) {
        if self.phase() == Phase::Held(By::Pointer(ev.pointer_id())) {
            if self.outside(point(ev)) {
                self.end();
            } else {
                self.let_go();
            }
        }
    }

    /// Something scrolled. A list elsewhere on the page that scrolls by itself moves nothing here.
    fn scrolled(self) {
        if !matches!(self.held_by(), Some(By::Pointer(_) | By::Key(_))) {
            return;
        }
        let was = self.state.with_value(|s| s.place);
        let moved = self.rect().is_none_or(|r| {
            (r.left() - was.0).abs() > MOVED_PX || (r.top() - was.1).abs() > MOVED_PX
        });
        if moved {
            self.end();
        }
    }

    /// Ends a hold, but not a sheet: for what a person does elsewhere while the sheet asks.
    fn end_held(self) {
        if self.held_by().is_some() {
            self.end();
        }
    }

    /// The listeners on the window, while the button is in the page.
    fn listen(self, page_key: MaybeProp<String>) {
        watch_spent_keys();
        capture("keydown", move |ev| {
            if let Some(ev) = ev.dyn_ref() {
                self.key_down(ev, page_key);
            }
        });
        capture("keyup", move |ev| {
            if let Some(ev) = ev.dyn_ref() {
                self.key_up(ev);
            }
        });
        capture("pointerdown", move |ev| {
            if let Some(ev) = ev.dyn_ref() {
                self.pointer_down_anywhere(ev);
            }
        });
        capture("pointerup", move |ev| {
            if let Some(ev) = ev.dyn_ref() {
                self.pointer_up(ev);
            }
        });
        capture("pointercancel", move |ev| {
            let id = ev
                .dyn_ref::<web_sys::PointerEvent>()
                .map(web_sys::PointerEvent::pointer_id);
            if id.is_some_and(|id| self.held_by() == Some(By::Pointer(id))) {
                self.end();
            }
        });
        capture("scroll", move |_| self.scrolled());
        // `blur` does not bubble: only the window's own arrives here.
        let blurred = window_event_listener(ev::blur, move |_| self.end_held());
        let hidden = window_event_listener(ev::visibilitychange, move |_| {
            if document_of_page().is_some_and(|d| d.hidden()) {
                self.end_held();
            }
        });
        on_cleanup(move || {
            self.end();
            blurred.remove();
            hidden.remove();
        });
    }
}

/// Where a pointer is in the window.
fn point(ev: &web_sys::PointerEvent) -> (f64, f64) {
    (f64::from(ev.client_x()), f64::from(ev.client_y()))
}

/// A text that says something.
fn said(text: MaybeProp<String>) -> Signal<Option<String>> {
    Signal::derive(move || text.get().filter(|text| !text.trim().is_empty()))
}

/// A button that acts after it was held for a set time.
///
/// ```ignore
/// <HoldButton label="Open the valve" on_hold=open_valve />
/// <HoldButton
///     label="Start the pump"
///     kind=ButtonKind::Danger
///     hold_ms=2000
///     confirm="The pump starts at once and fills the tank."
///     on_hold=start
/// />
/// // Held with the key E from anywhere, large, and the page knows of every try (0.11.0):
/// <HoldButton
///     label="Open the gate"
///     detail="The water runs into the lower basin"
///     holding_label="Keep holding"
///     size=ButtonSize::Huge
///     hold_key="KeyE"
///     gap_ms=200
///     on_start=begun
///     on_release=let_go
///     on_hold=open_gate
/// />
/// ```
#[component]
pub fn HoldButton(
    /// What it does; the button's text, its accessible name and the sheet's title. A label that
    /// changes while the button is held ends the hold: it would act on another meaning than the one
    /// it began with. What is to be read during the hold is `holding_label`.
    #[prop(into)]
    label: Signal<String>,
    /// Runs once per hold (after the sheet's answer with `confirm`).
    #[prop(into)]
    on_hold: Callback<()>,
    /// Runs when a hold begins (0.11.0): a press on the button, the `hold_key`, or the sheet that
    /// opens for a click without a press. Exactly one `on_hold` or one `on_release` follows.
    #[prop(optional, into)]
    on_start: Option<Callback<()>>,
    /// Runs when a hold ended without acting (0.11.0), for whatever reason: let go too early,
    /// Escape, the button switched off or taken out of the page, the sheet closed without a yes.
    /// It gets the time the button was held (without the gaps); for a click without a press the time
    /// the sheet was open. A `<fieldset>` switched off around the button is only seen when the time
    /// is up (the browser tells nobody), and one switched off and on again within one hold not at
    /// all: switch the button itself off with `disabled` where that matters.
    #[prop(optional, into)]
    on_release: Option<Callback<Duration>>,
    /// How long to hold, in milliseconds (200 to 10000).
    #[prop(default = 1000)]
    hold_ms: u32,
    /// How long the finger or the key may be let go without ending the hold, in milliseconds
    /// (0.11.0; 0 to 1000): for gloves and a trackpad that loses the contact. The time to hold
    /// stands still meanwhile, and nothing happens while the button is not held.
    #[prop(optional)]
    gap_ms: u32,
    /// A key that holds the button wherever the focus is (0.11.0), named by its place on the
    /// keyboard (`KeyboardEvent.code`: `"KeyE"`, `"F8"`, `"Space"`). Not with Ctrl, Alt or Meta, not
    /// while the focus is in a text entry, and not while a sheet is open
    /// ([`use_keys_reach`](crate::use_keys_reach) tells the page).
    #[prop(optional, into)]
    hold_key: MaybeProp<String>,
    /// What the hint calls that key, where the letter at that place is another one on the person's
    /// keyboard; without it `E` for `KeyE`.
    #[prop(optional, into)]
    hold_key_label: MaybeProp<String>,
    /// The second step: after the hold a sheet names this effect ("The pump starts at once.") and
    /// asks. Empty or absent: the hold acts.
    #[prop(optional, into)]
    confirm: MaybeProp<String>,
    /// What the sheet says when it opens for a click without a press and there is no `confirm`
    /// (0.11.0): the effect. Without it the `detail`, else a question of the kit's.
    #[prop(optional, into)]
    sheet_text: MaybeProp<String>,
    /// A second line on the button that names the effect (0.11.0); its description for a screen
    /// reader.
    #[prop(optional, into)]
    detail: MaybeProp<String>,
    /// Stands in the place of the label while the button is held (0.11.0). The button has room for
    /// both, so it keeps its size; its name stays the label.
    #[prop(optional, into)]
    holding_label: MaybeProp<String>,
    #[prop(optional)] kind: ButtonKind,
    #[prop(optional)] size: ButtonSize,
    #[prop(optional, into)] icon: MaybeProp<Icon>,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// The action runs: a press does nothing, the button says so (`aria-busy`, `aria-disabled`), it
    /// keeps the focus, and a small spinner replaces the icon.
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// The back gesture closes the sheet (as on `ConfirmSheet`).
    #[prop(optional)]
    back_closes: bool,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let ms = hold_time(hold_ms);
    let off = Signal::derive(move || disabled.get() || busy.get());
    let (confirm, sheet_text) = (said(confirm), said(sheet_text));
    let (detail, holding_label) = (said(detail), said(holding_label));
    let hold_key_label = said(hold_key_label);
    let hold = Hold {
        state: StoredValue::new(State {
            phase: Phase::Idle,
            count: Count::default(),
            timer: None,
            turn: 0,
            due: 0.0,
            at: (0.0, 0.0),
            place: (0.0, 0.0),
            second: None,
            sheets: 0,
        }),
        node: NodeRef::new(),
        bar: NodeRef::new(),
        holding: RwSignal::new(false),
        waiting: RwSignal::new(false),
        asking: RwSignal::new(false),
        short: RwSignal::new(0),
        presses: StoredValue::new(0),
        off,
        confirm,
        ms,
        gap: gap_ms.min(1000),
        on_start,
        on_hold,
        on_release,
    };
    let Hold {
        node,
        bar,
        holding,
        waiting,
        asking,
        short,
        ..
    } = hold;

    if in_browser() {
        // Switched off while it is held or while the sheet asks: nothing happens any more.
        Effect::new(move |_| {
            if off.get() {
                hold.end();
            }
        });
        Effect::new(move |before: Option<String>| {
            let now = label.get();
            if before.is_some_and(|before| before != now) {
                hold.end();
            }
            now
        });
        // The sheet was closed, by whatever way: a yes took the hold before.
        Effect::new(move |_| {
            if !asking.get() && hold.phase() == Phase::Asking {
                hold.end();
            }
        });
        hold.listen(hold_key);
    }

    let lead = move || {
        if busy.get() {
            Some(view! { <span class="spinner small" aria-hidden="true"></span> }.into_any())
        } else {
            icon.get().map(|which| draw(which).into_any())
        }
    };
    let base = ["btn", kind.class(), size.class(), "hold-btn long-press"]
        .into_iter()
        .filter(|class| !class.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let state_class = move || {
        holding.get().then(|| {
            let class = if waiting.get() {
                "holding hold-gap"
            } else {
                "holding"
            };
            class.to_string()
        })
    };
    let page_key = Signal::derive(move || hold_key.get().filter(|code| !code.is_empty()));
    let hint_id = uid("hold-hint");
    let detail_id = uid("hold-detail");
    let described = {
        let (hint, detail_id) = (hint_id.clone(), detail_id.clone());
        move || match detail.get() {
            Some(_) => format!("{detail_id} {hint}"),
            None => hint.clone(),
        }
    };
    let words = move || match holding_label.get() {
        Some(_) => view! {
            <span class="hold-says">
                <span class="hold-label">{move || label.get()}</span>
                <span class="hold-keep">{move || holding_label.get()}</span>
            </span>
        }
        .into_any(),
        None => (move || label.get()).into_any(),
    };
    let question = Signal::derive(move || {
        confirm
            .get()
            .or_else(|| sheet_text.get())
            .or_else(|| detail.get())
            .unwrap_or_else(|| texts().live.hold_question.to_string())
    });
    view! {
        <div class=class_attr("hold", class)>
            <button
                node_ref=node
                id=move || id.get()
                class=move || join_class(&base, state_class())
                type="button"
                disabled=move || disabled.get()
                aria-disabled=move || (busy.get() && !disabled.get()).then_some("true")
                aria-busy=move || busy.get().then_some("true")
                aria-label=move || {
                    (detail.get().is_some() || holding_label.get().is_some()).then(|| label.get())
                }
                aria-describedby=described
                aria-keyshortcuts=move || {
                    let code = page_key.get()?;
                    let one = hold_key_label.get().filter(|name| name.chars().count() == 1);
                    Some(one.unwrap_or_else(|| key_value(&code).to_string()))
                }
                on:pointerdown=move |ev| hold.pointer_down(&ev)
                on:pointermove=move |ev| hold.pointer_move(&ev)
                on:pointerleave=move |ev| {
                    // A finger that was lifted leaves too, and may come back; a mouse is elsewhere.
                    if ev.pointer_type() == "mouse"
                        && matches!(hold.phase(), Phase::Gap(By::Pointer(_)))
                    {
                        hold.end();
                    }
                }
                on:blur=move |_| {
                    if matches!(hold.held_by(), Some(By::Pointer(_) | By::Key(_))) {
                        hold.end();
                    }
                }
                on:contextmenu=move |ev| ev.prevent_default()
                on:keydown=move |ev| {
                    if matches!(ev.key().as_str(), " " | "Enter") {
                        ev.prevent_default();
                        if !ev.repeat() {
                            hold.press(By::Key(HeldKey::of(&ev)), (0.0, 0.0));
                            // Its repeats must not press what has the focus by then (the sheet's
                            // button, or what the app puts in the place of this one).
                            spend(&ev, false);
                        }
                    }
                }
                on:keyup=move |ev| {
                    if ev.key() == " " {
                        ev.prevent_default();
                    }
                }
                on:click=move |ev| {
                    // A press sends a count of 1 or more; a click without one was not a press.
                    if ev.detail() == 0 {
                        hold.ask();
                    }
                }
            >
                {lead}
                <span>
                    {words}
                    {move || {
                        detail
                            .get()
                            .map(|_| {
                                view! {
                                    <span id=detail_id.clone() class="hold-detail">
                                        {move || detail.get()}
                                    </span>
                                }
                            })
                    }}
                </span>
                <span class="hold-bar" aria-hidden="true" node_ref=bar></span>
            </button>
            <span
                id=hint_id
                class=move || { if short.get() > 0 { "hold-hint again" } else { "hold-hint" } }
            >
                {move || {
                    let time = seconds(lang(), ms);
                    match page_key.get() {
                        None => fill(texts().live.hold_for, &[("time", &time)]),
                        Some(code) => {
                            let key = hold_key_label.get().unwrap_or_else(|| key_name(&code, texts()));
                            fill(texts().live.hold_or_key, &[("time", &time), ("key", &key)])
                        }
                    }
                }}
            </span>
            <ConfirmSheet
                open=asking
                title=label
                text=question
                confirm_label=label
                danger=kind == ButtonKind::Danger || kind == ButtonKind::DangerText
                back_closes=back_closes
                on_confirm=Callback::new(move |()| hold.yes())
            />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aba_core::Lang;

    #[test]
    fn the_time_to_hold_has_bounds_and_is_written_in_seconds() {
        assert_eq!((hold_time(0), hold_time(1500)), (200, 1500));
        assert_eq!(hold_time(60_000), 10_000);
        assert_eq!(seconds(Lang::English, 1000), "1 s");
        assert_eq!(seconds(Lang::German, 1500), "1,5 s");
    }

    #[test]
    fn the_time_stands_still_while_the_button_is_let_go() {
        let mut held = Count::from(100.0);
        assert_eq!(held.total(400.0), 300.0);
        held.stand(400.0);
        assert_eq!(held.total(600.0), 300.0, "the gap does not count");
        held.go_on(600.0);
        assert_eq!(held.total(900.0), 600.0);
        assert_eq!(held.total(500.0), 300.0, "never less than before");
    }

    #[test]
    fn a_gap_is_taken_up_by_the_same_kind_of_hand() {
        assert!(By::Pointer(4).again(&By::Pointer(5)), "a finger's new id");
    }

    #[test]
    fn a_key_is_named_by_its_place() {
        let (en, de) = (
            aba_core::texts(Lang::English),
            aba_core::texts(Lang::German),
        );
        assert_eq!(key_name("KeyE", en), "E");
        assert_eq!((key_value("Digit3"), key_value("Numpad3")), ("3", "3"));
        assert_eq!(key_name("Space", de), "Leertaste");
        assert_eq!(
            (key_value("Space"), key_value("NumpadEnter")),
            ("Space", "Enter")
        );
        assert_eq!(
            (key_value("F8"), key_value("NumpadAdd")),
            ("F8", "NumpadAdd")
        );
        assert_eq!(key_value("Keyboard"), "Keyboard");
    }
}

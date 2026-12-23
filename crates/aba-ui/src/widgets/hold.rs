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
//! - `on_let_go` runs when the finger or the key is off (0.13.0), after `on_hold` or `on_release` and
//!   before the next `on_start`. What ends a hold while the finger stays down is not a letting go.
//! - With a [`HoldControl`] the program ends a hold that runs and says why (0.13.0).
//! - With `hold_key_over_sheets` the key also holds the button while dialogs of the kit are open
//!   (0.13.0); a sign above them shows it.
//!
//! What the hold does is one [`Phase`] in [`Hold`]: whoever takes it out of a hold ([`Hold::over`])
//! runs the one callback that is due. Who is down is kept apart from it (`State::hand`), because a
//! finger stays when its hold is over: [`Hold::settle`] alone says that it is off.

use std::cell::RefCell;
use std::time::Duration;

use leptos::ev;
use leptos::leptos_dom::helpers::TimeoutHandle;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use aba_core::fill;
use aba_core::format::number;

use super::button::{ButtonKind, ButtonSize};
use super::common::{class_attr, join_class};
use super::notice::{Notice, NoticeKind, NoticeSize};
use crate::flows::keys::{
    Cover, HeldKey, cover, dialogs_changed, is_spent, passes_sheets, spend, typing,
    watch_spent_keys,
};
use crate::icon::{Icon, icon as draw};
use crate::lang::{Texts, lang, texts};
use crate::over;
use crate::sheet::ConfirmSheet;
use crate::util::{
    after, after_cancellable, capture, document_of_page, in_browser, is_off, monotonic_ms, uid,
};

/// How long the hint stands out after a press that was too short, and the least time a program's
/// reason stands in its place.
const HINT_MS: u64 = 3000;
/// How long the reason waits to be said after the button's own sheet closed: the page behind a modal
/// dialog is not heard.
const HEARD_MS: u64 = 150;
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
    /// Who is down, whether the hold still runs or not; none once the finger or the key is off, or
    /// when nobody will tell.
    hand: Option<By>,
    /// The kind of that pointer (`mouse`, `touch`, `pen`): only one of a kind is the primary one.
    kind: String,
    /// `on_start` ran, and `on_let_go` has not yet.
    owed: bool,
    /// One of the page's callbacks runs: `on_let_go` waits until it is through.
    telling: bool,
    /// The number of the press, from 1.
    press: u32,
    /// Its key passes the dialogs of the kit.
    passing: bool,
    /// The program's reason stood long enough to be read.
    read: bool,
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
    /// What the program said when it ended the hold.
    reason: RwSignal<Option<String>>,
    /// The key holds the button, or did last, and a dialog lies over it.
    covered: RwSignal<bool>,
    hint: NodeRef<leptos::html::Span>,
    alert: NodeRef<leptos::html::Span>,
    /// The bar of the sign over the dialogs.
    sign: NodeRef<leptos::html::Span>,
    over_sheets: bool,
    control: Option<HoldControl>,
    off: Signal<bool>,
    confirm: Signal<Option<String>>,
    ms: u32,
    gap: u32,
    on_start: Option<Callback<()>>,
    on_hold: Callback<()>,
    on_release: Option<Callback<Duration>>,
    on_let_go: Option<Callback<()>>,
}

/// What a program ends a hold with (0.13.0): made once by the page, handed to a [`HoldButton`] as
/// `control`, and asked for the press that has just begun. `Copy`.
///
/// ```ignore
/// let control = HoldControl::new();
/// let begun = move |()| {
///     let press = control.press();
///     spawn_local(async move {
///         if let Err(why) = ask_the_program().await {
///             press.end(why);
///         }
///     });
/// };
/// view! { <HoldButton label="Open the gate" control on_start=begun on_hold=act /> }
/// ```
#[derive(Clone, Copy)]
pub struct HoldControl(StoredValue<HoldPress>);

/// One press of a [`HoldButton`], from [`HoldControl::press`] (0.13.0). `Copy`.
#[derive(Clone, Copy)]
pub struct HoldPress(Option<(Hold, u32)>);

impl Default for HoldControl {
    fn default() -> Self {
        HoldControl::new()
    }
}

impl HoldControl {
    pub fn new() -> HoldControl {
        HoldControl(StoredValue::new(HoldPress(None)))
    }

    /// The press that began last: take it in `on_start` and keep it for the answer that comes later.
    /// Before the first press it is one whose [`end`](HoldPress::end) does nothing.
    pub fn press(self) -> HoldPress {
        self.0.try_get_value().unwrap_or(HoldPress(None))
    }
}

impl HoldPress {
    /// Ends exactly this press, at once: while it is held, while it is let go within its gap, and
    /// while its sheet asks (the sheet closes). `on_release` follows, and `on_let_go` when the finger
    /// is off. `why` stands in the place of the hint until then, and for three seconds at least; an
    /// empty text brings the usual hint out.
    ///
    /// `false`, and nothing changes, when the press has acted or has ended already, when another one
    /// runs, or when the button is gone. After an act that is too late: only the program itself can
    /// refuse the action then.
    #[allow(clippy::must_use_candidate)]
    pub fn end(self, why: impl Into<String>) -> bool {
        let Some((hold, press)) = self.0 else {
            return false;
        };
        let runs = hold
            .state
            .try_with_value(|s| s.press == press && s.phase != Phase::Idle);
        runs == Some(true) && hold.end_with(Some(why.into()))
    }
}

/// A button that names a key, in the order they came into the page.
#[derive(Clone, Copy)]
struct Keyed {
    hold: Hold,
    key: Signal<Option<String>>,
}

thread_local! {
    static KEYED: RefCell<Vec<Keyed>> = const { RefCell::new(Vec::new()) };
}

/// A button that names the pressed key: the dialog it stands in (0 for the page, then from the lowest
/// open one up), whether a person sees it, and whether it takes no press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Named {
    layer: usize,
    shown: bool,
    off: bool,
}

/// Which of the buttons (in the page's order) takes the key: the first that is not off in the
/// uppermost layer that shows one. Never one below that layer: the hint a person reads is the upper
/// one's, and it says what the key does.
fn takes_key(all: &[Named]) -> Option<usize> {
    let top = all.iter().filter(|b| b.shown).map(|b| b.layer).max()?;
    all.iter().position(|b| b.shown && b.layer == top && !b.off)
}

/// The layer `node` stands in, among the open dialogs (the lowest first): 0 for the page.
fn layer_of(node: &web_sys::Node, open: &[web_sys::HtmlDialogElement]) -> usize {
    open.iter()
        .rposition(|dialog| dialog.contains(Some(node)))
        .map_or(0, |at| at + 1)
}

/// Whether the key at the place `code` goes to `hold`, one of several buttons that may name it.
fn key_goes_to(hold: Hold, code: &str, open: &[web_sys::HtmlDialogElement]) -> bool {
    // Copied first: reading a signal may run the page's own code.
    let all = KEYED.with_borrow(Clone::clone);
    let mut named: Vec<(web_sys::HtmlButtonElement, Hold)> = all
        .into_iter()
        .filter(|k| k.key.try_get_untracked().flatten().as_deref() == Some(code))
        .filter_map(|k| Some((k.hold.node.try_get_untracked().flatten()?, k.hold)))
        .collect();
    named.sort_by(|(a, _), (b, _)| {
        let follows = |a: &web_sys::Node, b: &web_sys::Node| {
            a.compare_document_position(b) & web_sys::Node::DOCUMENT_POSITION_FOLLOWING != 0
        };
        follows(b, a).cmp(&follows(a, b))
    });
    let states: Vec<Named> = named
        .iter()
        .map(|(node, hold)| Named {
            layer: layer_of(node, open),
            shown: is_shown(node),
            off: hold.is_off() || is_inert(node),
        })
        .collect();
    takes_key(&states).is_some_and(|at| named[at].1.state == hold.state)
}

/// Whether a person can see the button: it has a size and is not hidden.
fn is_shown(node: &web_sys::HtmlElement) -> bool {
    let unseen = web_sys::window()
        .and_then(|w| w.get_computed_style(node).ok().flatten())
        .and_then(|style| style.get_property_value("visibility").ok())
        .is_some_and(|visibility| visibility != "visible" && !visibility.is_empty());
    !unseen && (node.offset_width() != 0 || node.offset_height() != 0) && check_visibility(node)
}

/// The browser's `checkVisibility()`: false inside a closed `<details>`, whose content still has a
/// size where the browser only skips drawing it. True where the browser has no such question.
fn check_visibility(node: &web_sys::HtmlElement) -> bool {
    js_sys::Reflect::get(node, &"checkVisibility".into())
        .ok()
        .and_then(|ask| ask.dyn_into::<js_sys::Function>().ok())
        .and_then(|ask| ask.call0(node).ok())
        .and_then(|answer| answer.as_bool())
        .unwrap_or(true)
}

/// Whether the app put the button into a part of the page that takes no input. (What a modal dialog
/// does to the page behind it is no attribute.)
fn is_inert(node: &web_sys::Element) -> bool {
    node.closest("[inert]").ok().flatten().is_some()
}

/// A new hold that follows the last one in the same moment: the bar starts over, where the class that
/// moves it never went.
fn restart(element: Option<&web_sys::HtmlElement>, class: &str) {
    if let Some(element) = element.filter(|el| el.class_list().contains(class)) {
        let _ = element.class_list().remove_1(class);
        let _ = element.offset_height();
        let _ = element.class_list().add_1(class);
    }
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

    /// The number of the press that runs or ran last.
    fn press_now(self) -> u32 {
        self.state.try_with_value(|s| s.press).unwrap_or_default()
    }

    fn hand(self) -> Option<By> {
        self.state.try_with_value(|s| s.hand.clone()).flatten()
    }

    /// Before a new press begins: what held the button before is off by now, or another hand takes
    /// over, and the page hears that first. Whether a press may begin.
    fn make_room(self) -> bool {
        if self.state.try_with_value(|s| s.telling) != Some(false) {
            return false;
        }
        self.hand_off();
        self.state.try_with_value(|s| s.owed) == Some(false) && !self.is_off()
    }

    /// A new press has begun, and the page hears of it.
    fn begun(self) {
        self.short.set(0);
        self.clear_reason();
        if let Some(control) = self.control {
            let press = HoldPress(Some((self, self.press_now())));
            control.0.try_set_value(press);
        }
        self.tell(|| {
            if let Some(on_start) = self.on_start {
                on_start.run(());
            }
        });
    }

    /// A press: it begins a hold, or takes up the one that was let go within the gap.
    fn press(self, by: By, at: (f64, f64), passing: bool) -> bool {
        if self.is_off() || (self.phase() == Phase::Idle && !self.make_room()) {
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
                s.press = s.press.wrapping_add(1).max(1);
                s.passing = passing;
                s.owed = true;
            } else {
                s.count.go_on(now);
            }
            s.hand = Some(by.clone());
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
            self.holding.set(true);
            self.look_over();
            self.start_sign();
            restart(self.node.get_untracked().as_deref(), "holding");
            restart(self.sign.get_untracked().as_deref(), "runs");
            self.begun();
        }
        true
    }

    /// Runs one of the page's callbacks. `on_let_go` waits until it is through, whatever it does.
    fn tell(self, what: impl FnOnce()) {
        let before = self
            .state
            .try_update_value(|s| std::mem::replace(&mut s.telling, true));
        what();
        self.state
            .try_update_value(|s| s.telling = before.unwrap_or_default());
        self.settle();
    }

    /// The one place that says that the finger is off: called after every end and every letting go. It
    /// is due once per start, when both are over: the hold (its sheet too) and the hand.
    fn settle(self) {
        let due = self.state.try_update_value(|s| {
            let due = s.owed && !s.telling && s.hand.is_none() && s.phase == Phase::Idle;
            s.owed &= !due;
            due
        });
        if due == Some(true) {
            if let Some(on_let_go) = self.on_let_go {
                on_let_go.try_run(());
            }
            self.reason_was_read();
        }
    }

    /// Nothing holds the button any more. A hold that runs is not ended by this.
    fn hand_off(self) {
        self.state.try_update_value(|s| s.hand = None);
        self.settle();
    }

    /// The hand went up.
    fn went_up(self, inside: bool) {
        self.state.try_update_value(|s| s.hand = None);
        if matches!(self.phase(), Phase::Held(_)) {
            if inside {
                self.let_go();
            } else {
                self.end();
            }
        }
        self.settle();
    }

    /// The hand is gone and nobody saw it go, or nobody will tell: the hold is not held any more.
    fn lost(self) {
        self.state.try_update_value(|s| s.hand = None);
        self.end_held();
        self.settle();
    }

    /// The button goes. Nothing is left to wait for, not even a callback of the page that took it out.
    fn gone(self) {
        self.state.try_update_value(|s| s.hand = None);
        self.end();
        self.state.try_update_value(|s| s.telling = false);
        self.settle();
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
        let (at, sheets, passing) = self.state.with_value(|s| (s.at, s.sheets, s.passing));
        let away = match by {
            By::Pointer(_) => self.is_out_of_reach() || self.outside(at),
            By::Key(_) | By::PageKey(_) => self.is_out_of_reach(),
        };
        let shut = if passing {
            cover() == Cover::Other
        } else {
            self.sheets_over() > sheets
        };
        if self.is_off() || away || shut {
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
            self.tell(|| self.on_hold.run(()));
        }
    }

    /// A click that was not a press: the sheet asks.
    fn ask(self) {
        if self.is_off() || self.phase() != Phase::Idle || !self.make_room() {
            return;
        }
        self.state.update_value(|s| {
            s.phase = Phase::Asking;
            s.count = Count::from(monotonic_ms());
            s.press = s.press.wrapping_add(1).max(1);
            s.passing = false;
            s.owed = true;
        });
        self.look_over();
        self.asking.set(true);
        self.begun();
    }

    /// The sheet was answered with yes.
    fn yes(self) {
        if self.phase() == Phase::Asking && !self.is_off() && self.over().is_some() {
            self.asking.set(false);
            self.tell(|| self.on_hold.run(()));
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
        self.end_with(None);
    }

    /// [`Hold::end`]; with `why` it is the program that ends it. Whether there was a hold to end.
    fn end_with(self, why: Option<String>) -> bool {
        let was_held = self.held_by().is_some();
        let Some(held) = self.over() else {
            return false;
        };
        if self.asking.try_get_untracked() == Some(true) {
            self.asking.try_set(false);
        }
        let by_program = why.is_some();
        match why.filter(|why| !why.trim().is_empty()) {
            Some(why) => self.show_reason(why, !was_held),
            None if was_held || by_program => self.show_hint(),
            None => {}
        }
        self.tell(|| {
            if let Some(on_release) = self.on_release {
                on_release.try_run(Duration::from_secs_f64(held.max(0.0) / 1000.0));
            }
        });
        true
    }

    fn show_hint(self) {
        let press = self.press_now();
        self.short.try_set(press);
        after(HINT_MS, move || {
            if self.short.try_get_untracked() == Some(press) {
                self.short.set(0);
            }
        });
    }

    /// Puts the program's reason into the place of the hint, and has it said once: by the sign when a
    /// dialog lies over the button, else beside the button.
    fn show_reason(self, why: String, after_sheet: bool) {
        let press = self.press_now();
        self.state.try_update_value(|s| s.read = false);
        self.fit_reason();
        self.look_over();
        if self.covered.try_get_untracked() != Some(true) {
            if after_sheet {
                let why = why.clone();
                after(HEARD_MS, move || {
                    if self.press_now() == press {
                        self.say(Some(&why));
                    }
                });
            } else {
                self.say(Some(&why));
            }
        }
        self.reason.try_set(Some(why));
        after(HINT_MS, move || {
            if self.press_now() == press {
                self.state.try_update_value(|s| s.read = true);
                self.reason_was_read();
            }
        });
    }

    /// The live region beside the button: emptied first, so the same words twice are said twice.
    fn say(self, text: Option<&str>) {
        if let Some(alert) = self.alert.try_get_untracked().flatten() {
            alert.set_text_content(None);
            if text.is_some() {
                alert.set_text_content(text);
            }
        }
    }

    /// How many lines the hint's place has: a longer reason ends there with an ellipsis.
    fn fit_reason(self) {
        let Some(hint) = self.hint.try_get_untracked().flatten() else {
            return;
        };
        let line = web_sys::window()
            .and_then(|w| w.get_computed_style(&hint).ok().flatten())
            .and_then(|style| style.get_property_value("line-height").ok())
            .and_then(|high| high.trim_end_matches("px").parse::<f64>().ok())
            .filter(|high| *high > 0.0);
        if let Some(line) = line {
            let lines = (f64::from(hint.client_height()) / line + 0.1)
                .floor()
                .max(2.0);
            let _ = web_sys::HtmlElement::style(&hint)
                .set_property("--hold-lines", &format!("{lines}"));
        }
    }

    /// The reason goes when both are over: the time to read it, and the finger.
    fn reason_was_read(self) {
        if self.state.try_with_value(|s| s.read && !s.owed) == Some(true) {
            self.clear_reason();
        }
    }

    fn clear_reason(self) {
        if self.reason.try_get_untracked().flatten().is_some() {
            self.reason.try_set(None);
        }
        self.say(None);
    }

    // ---- the dialogs over it ----

    /// Whether dialogs of the kit lie over the button, its own sheet not counted.
    fn is_covered(self) -> bool {
        let node = self.node.try_get_untracked().flatten();
        let (Some(node), Some(mut open)) = (node, over::open_dialogs()) else {
            return false;
        };
        let parent = node.parent_element();
        open.retain(|dialog| dialog.parent_element() != parent);
        layer_of(&node, &open) < open.len()
    }

    /// Whether the sign belongs above the dialogs now.
    fn look_over(self) {
        let passing = self.state.try_with_value(|s| s.passing) == Some(true);
        let now = passing && self.is_covered();
        if self.covered.try_get_untracked() != Some(now) {
            self.covered.try_set(now);
        }
    }

    /// A dialog opened or closed. One of the app's own stops a key that passes the kit's.
    fn dialogs_changed(self) {
        let passing = self.state.try_with_value(|s| s.passing) == Some(true);
        if passing && cover() == Cover::Other {
            self.end_held();
        }
        self.look_over();
    }

    /// The bar of the sign starts at the part that is held.
    fn start_sign(self) {
        let Some(bar) = self.sign.try_get_untracked().flatten() else {
            return;
        };
        let now = monotonic_ms();
        let held = self
            .state
            .try_with_value(|s| s.count.total(now))
            .unwrap_or_default();
        let ms = f64::from(self.ms);
        let style = web_sys::HtmlElement::style(&bar);
        let part = (held / ms).clamp(0.0, 1.0);
        let _ = style.set_property("--hold-part", &format!("{part:.4}"));
        let left = (ms - held).max(0.0).ceil();
        let _ = style.set_property("--hold-time", &format!("{left}ms"));
    }

    // ---- what happens on the page ----

    /// Every key, before the page sees it.
    fn key_down(self, ev: &web_sys::KeyboardEvent, page_key: Signal<Option<String>>) {
        let key = HeldKey::of(ev);
        if !ev.repeat() && self.is_held_with(&key) {
            // It goes down anew, so its last `keyup` never arrived.
            self.lost();
        }
        if ev.key() == "Escape" && self.held_by().is_some() {
            // Ends the hold and nothing else: not the sheet around it, no shortcut of the page.
            spend(ev, true);
            self.end();
            return;
        }
        let code = ev.code();
        let named = page_key.try_get_untracked().flatten().as_deref() == Some(code.as_str());
        if !named
            || ev.repeat()
            || ev.ctrl_key()
            || ev.alt_key()
            || ev.meta_key()
            || typing(ev)
            || is_spent(ev)
        {
            return;
        }
        // A dialog of the app's own stops the key for every button.
        let Some(open) = over::open_dialogs() else {
            return;
        };
        let passing = self.over_sheets && passes_sheets(key_value(&code));
        if (open.is_empty() || passing)
            && key_goes_to(self, &code, &open)
            && self.press(By::PageKey(key), (0.0, 0.0), passing)
        {
            spend(ev, false);
        }
    }

    /// Whether this key is down on the button, whether the hold still runs or not.
    fn is_held_with(self, key: &HeldKey) -> bool {
        matches!(self.hand(), Some(By::Key(down) | By::PageKey(down)) if down.is(key))
    }

    /// Not shown, or in a part of the page that takes no input: no key holds it.
    fn is_out_of_reach(self) -> bool {
        let node = self.node.try_get_untracked().flatten();
        node.is_none_or(|node| !is_shown(&node) || is_inert(&node))
    }

    fn key_up(self, ev: &web_sys::KeyboardEvent) {
        if self.is_held_with(&HeldKey::of(ev)) {
            self.went_up(true);
        }
    }

    /// A pointer goes down somewhere on the page.
    fn pointer_down_anywhere(self, ev: &web_sys::PointerEvent) {
        // There is one primary pointer of a kind at a time: a new one means the last one is off.
        if ev.is_primary()
            && matches!(self.hand(), Some(By::Pointer(_)))
            && self.state.try_with_value(|s| s.kind == ev.pointer_type()) == Some(true)
        {
            self.lost();
        }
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
        if self.press(By::Pointer(id), point(ev), false) {
            self.state.update_value(|s| s.kind = ev.pointer_type());
        }
    }

    /// Whether this pointer is down on the button, whether the hold still runs or not.
    fn is_held_by(self, ev: &web_sys::PointerEvent) -> bool {
        self.state
            .try_with_value(|s| s.hand == Some(By::Pointer(ev.pointer_id())))
            == Some(true)
    }

    fn pointer_move(self, ev: &web_sys::PointerEvent) {
        if !self.is_held_by(ev) {
            return;
        }
        let outside = self.outside(point(ev));
        if outside {
            self.end_held();
        } else {
            self.state.update_value(|s| s.at = point(ev));
        }
        // With a second mouse button down, letting go of the first one is only a move; and one that
        // was let go where nobody told us shows here.
        if ev.buttons() & 1 == 0 {
            self.went_up(!outside);
        }
    }

    fn pointer_up(self, ev: &web_sys::PointerEvent) {
        if self.is_held_by(ev) {
            self.went_up(!self.outside(point(ev)));
        }
    }

    /// The menu of the browser opens somewhere else on the page: it takes the keys, and the `keyup`
    /// with them. (On the button none opens.)
    fn menu_asked(self, ev: &web_sys::Event) {
        let target = ev.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        let node = self.node.try_get_untracked().flatten();
        if (self.hand().is_none() && self.held_by().is_none())
            || node.is_some_and(|node| node.contains(target.as_ref()))
        {
            return;
        }
        self.end_held();
        // A finger or a mouse button that is down is told when it goes up, or the browser takes the
        // pointer and says so.
        if !matches!(self.hand(), Some(By::Key(_) | By::PageKey(_))) {
            return;
        }
        let (press, ev) = (self.press_now(), ev.clone());
        after(0, move || {
            // Where the page held it back, no menu opened, and the letting go will be told.
            if !ev.default_prevented() && self.press_now() == press {
                self.hand_off();
            }
        });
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
    fn listen(self, page_key: Signal<Option<String>>) {
        watch_spent_keys();
        KEYED.with_borrow_mut(|all| {
            all.push(Keyed {
                hold: self,
                key: page_key,
            });
        });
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
        // On the window too: a button that is off by now hears no moves of the finger on it.
        capture("pointermove", move |ev| {
            if let Some(ev) = ev.dyn_ref() {
                self.pointer_move(ev);
            }
        });
        capture("pointerup", move |ev| {
            if let Some(ev) = ev.dyn_ref() {
                self.pointer_up(ev);
            }
        });
        capture("pointercancel", move |ev| {
            if ev.dyn_ref().is_some_and(|ev| self.is_held_by(ev)) {
                self.lost();
            }
        });
        capture("contextmenu", move |ev| self.menu_asked(&ev));
        capture("scroll", move |_| self.scrolled());
        // `blur` does not bubble: only the window's own arrives here. Nobody tells a page without the
        // focus, or in the background, that the finger went.
        let blurred = window_event_listener(ev::blur, move |_| self.lost());
        let hidden = window_event_listener(ev::visibilitychange, move |_| {
            if document_of_page().is_some_and(|d| d.hidden()) {
                self.lost();
            }
        });
        on_cleanup(move || {
            KEYED.with_borrow_mut(|all| all.retain(|k| k.hold.state != self.state));
            self.gone();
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
/// // The page knows when the finger is off, and the key works behind an open sheet (0.13.0):
/// <HoldButton
///     label="Open the gate"
///     hold_key="KeyE"
///     hold_key_over_sheets=true
///     on_start=begun
///     on_release=ended_early
///     on_hold=open_gate
///     on_let_go=finger_off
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
    /// Runs when the finger or the key is off (0.13.0), once for each `on_start`: always after the
    /// `on_hold` or `on_release` of that press, and always before the `on_start` of the next.
    ///
    /// What ends a hold while the finger stays (Escape, leaving the button, a second finger, a
    /// scroll, the button switched off, the program) is not a letting go: `on_release` comes at once,
    /// this one when the finger is really off. It also comes when nobody would tell later: the window
    /// loses the focus, the tab goes to the background, the button is taken out of the page; and
    /// before the next press when the letting go was lost. With a sheet it waits for the answer; for a
    /// click without a press it follows at once.
    #[prop(optional, into)]
    on_let_go: Option<Callback<()>>,
    /// The program can end a hold that runs, with a reason that stands in the place of the hint
    /// (0.13.0, [`HoldControl`]). The hint then has room for two lines at least from the start, so
    /// nothing moves; a longer reason is cut there and whole in its `title` and for a screen reader.
    /// It gets no more width than the button and the hint have: give a small button a wide place
    /// (`size`) where reasons are long.
    #[prop(optional)]
    control: Option<HoldControl>,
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
    /// ([`use_keys_reach`](crate::use_keys_reach) tells the page) unless `hold_key_over_sheets`.
    /// `"Escape"` is no key: it ends a hold. Of several buttons with one key only one is held: in the
    /// uppermost open sheet that shows one (else in the page) the first that is not off.
    #[prop(optional, into)]
    hold_key: MaybeProp<String>,
    /// The key also holds the button while sheets are open over it (0.13.0): every dialog the kit
    /// opened itself, a question too. Give it only to what matters more than anything a sheet can ask.
    ///
    /// Only a letter, a digit from 1 to 9 and F1 to F24 pass; a text field in the sheet keeps its
    /// keys while it has the focus; an app's own modal `<dialog>` stops the key
    /// ([`use_keys_reach_over_sheets`](crate::use_keys_reach_over_sheets) tells the page). While a
    /// sheet covers the button, a sign above it shows the hold and how it ended.
    #[prop(optional)]
    hold_key_over_sheets: bool,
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
    // Escape ends a hold, so it cannot be one.
    let page_key = Signal::derive(move || {
        hold_key
            .get()
            .filter(|code| !code.is_empty() && code != "Escape")
    });
    let hold = Hold {
        state: StoredValue::new(State {
            phase: Phase::Idle,
            hand: None,
            kind: String::new(),
            owed: false,
            telling: false,
            press: 0,
            passing: false,
            read: false,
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
        reason: RwSignal::new(None),
        covered: RwSignal::new(false),
        hint: NodeRef::new(),
        alert: NodeRef::new(),
        sign: NodeRef::new(),
        over_sheets: hold_key_over_sheets,
        control,
        off,
        confirm,
        ms,
        gap: gap_ms.min(1000),
        on_start,
        on_hold,
        on_release,
        on_let_go,
    };
    let Hold {
        node,
        bar,
        holding,
        waiting,
        asking,
        short,
        reason,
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
        if hold_key_over_sheets {
            let changed = dialogs_changed();
            Effect::new(move |_| {
                changed.get();
                hold.dialogs_changed();
            });
            Effect::new(move |_| {
                if hold.sign.get().is_some() {
                    hold.start_sign();
                }
            });
        }
        hold.listen(page_key);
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
    let key_said = move || {
        let code = page_key.get()?;
        Some(
            hold_key_label
                .get()
                .unwrap_or_else(|| key_name(&code, texts())),
        )
    };
    let usual = Signal::derive(move || {
        let time = seconds(lang(), ms);
        match key_said() {
            None => fill(texts().live.hold_for, &[("time", &time)]),
            Some(key) => fill(texts().live.hold_or_key, &[("time", &time), ("key", &key)]),
        }
    });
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
    let hint = if control.is_some() {
        let class = move || {
            if reason.get().is_some() {
                "hold-hint with-room said"
            } else if short.get() > 0 {
                "hold-hint with-room again"
            } else {
                "hold-hint with-room"
            }
        };
        view! {
            <span id=hint_id class=class node_ref=hold.hint>
                <span class="hold-room" aria-hidden="true">{move || usual.get()}</span>
                <span class="hold-now" title=move || reason.get()>
                    {move || reason.get().unwrap_or_else(|| usual.get())}
                </span>
            </span>
            <span class="sr-only" role="alert" node_ref=hold.alert></span>
        }
        .into_any()
    } else {
        view! {
            <span
                id=hint_id
                class=move || { if short.get() > 0 { "hold-hint again" } else { "hold-hint" } }
            >
                {move || usual.get()}
            </span>
        }
        .into_any()
    };
    let danger = kind == ButtonKind::Danger || kind == ButtonKind::DangerText;
    let sign = hold_key_over_sheets.then(|| {
        let shown = Memo::new(move |_| {
            hold.covered.get() && (holding.get() || short.get() > 0 || reason.get().is_some())
        });
        let says = Signal::derive(move || {
            if holding.get() {
                let key = key_said().unwrap_or_default();
                fill(texts().live.hold_over, &[("key", &key)])
            } else {
                reason.get().unwrap_or_else(|| usual.get())
            }
        });
        let bar = move || match (holding.get(), waiting.get()) {
            (true, false) => "hold-bar runs",
            (true, true) => "hold-bar runs hold-gap",
            (false, _) => "hold-bar",
        };
        move || {
            shown.get().then(|| {
                view! {
                    <Notice
                        over=true
                        kind=if danger { NoticeKind::Error } else { NoticeKind::Info }
                        size=NoticeSize::Big
                        title=label
                        text=says
                        class=if kind == ButtonKind::Practice {
                            "hold-over practice-area"
                        } else {
                            "hold-over"
                        }
                    >
                        <span class=bar aria-hidden="true" node_ref=hold.sign></span>
                    </Notice>
                }
                .into_any()
            })
        }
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
                        // A press that held another button already (its page key) is used up.
                        if !ev.repeat() && !is_spent(&ev) {
                            hold.press(By::Key(HeldKey::of(&ev)), (0.0, 0.0), false);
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
            {hint}
            <ConfirmSheet
                open=asking
                title=label
                text=question
                confirm_label=label
                danger=danger
                back_closes=back_closes
                on_confirm=Callback::new(move |()| hold.yes())
            />
            {sign}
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

    fn named(layer: usize, shown: bool, off: bool) -> Named {
        Named { layer, shown, off }
    }

    #[test]
    fn the_uppermost_layer_that_shows_a_button_takes_the_key() {
        let page = named(0, true, false);
        assert_eq!(takes_key(&[]), None);
        assert_eq!(takes_key(&[page, page]), Some(0), "the first of two");
        assert_eq!(takes_key(&[named(0, true, true), page]), Some(1), "off");
        assert_eq!(takes_key(&[page, named(1, true, false)]), Some(1));
        assert_eq!(
            takes_key(&[named(2, true, false), named(1, true, false), page]),
            Some(0)
        );
        // Never the one below, also when the one above takes nothing.
        assert_eq!(takes_key(&[page, named(1, true, true)]), None);
        // One that nobody sees is not there.
        assert_eq!(takes_key(&[page, named(1, false, false)]), Some(0));
        assert_eq!(takes_key(&[named(0, false, false)]), None);
    }

    #[test]
    fn a_press_without_a_hold_ends_nothing() {
        let owner = Owner::new();
        owner.with(|| {
            let control = HoldControl::new();
            assert!(!control.press().end("Too late"));
        });
    }

    #[test]
    fn the_key_of_a_hold_passes_a_sheet_by_what_stands_for_its_place() {
        for code in ["KeyE", "Digit3", "Numpad3", "F8"] {
            assert!(passes_sheets(key_value(code)), "{code}");
        }
        for code in [
            "Space",
            "Enter",
            "NumpadEnter",
            "Escape",
            "Tab",
            "ArrowUp",
            "Home",
            "End",
            "Digit0",
            "Numpad0",
            "NumpadAdd",
            "NumpadSubtract",
            "Minus",
            "Equal",
        ] {
            assert!(!passes_sheets(key_value(code)), "{code}");
        }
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

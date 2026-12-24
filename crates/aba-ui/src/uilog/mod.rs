//! The usage log in a browser app (0.13.0): what a widget tells (`told`), what waits on the device
//! and how it is sent (`outbox`), and the capture (`watch`, `page`). Its words, lines and rules are
//! `aba_core::uilog`, so that the script of server pages and the receiver hold the same.
//!
//! [`AppFrame`](crate::AppFrame) starts the capture before it builds the app's pages; an app without
//! the frame calls [`start`]. This file holds the start, the end and the state in between:
//!
//! - **Without the device's mark nothing happens:** no listener, no observer, no timer, no request. An
//!   app that says it may ask (`ui_log_asks`) asks its server once after the first frame, and records
//!   from a good answer on.
//! - **With the mark** the listeners feed a [`Recorder`], whose lines go into the [`Outbox`]. At most
//!   one timer runs, and none while nothing waits.
//! - **Every way in goes through [`enter`].** Whatever is missing or fails there ends the log for this
//!   page, never the app.

pub mod outbox;

mod page;
// What the widgets tell it (waits and notes): the capture listens here.
pub(crate) mod told;
mod watch;

#[cfg(feature = "uilog-probe")]
pub use told::probe;

use std::cell::{Cell, RefCell};

use aba_core::uilog::{Line, Mark, Raw, Recorder, Session, Start, UiRoutes, mark_lines};
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::shell::NavLink;
use crate::util::{document_of_page, in_browser, monotonic_ms, now_ms};
use outbox::{End, Outbox};
use page::{Look, Over};
use watch::Watch;

/// How much an app lets the usage log record. Whatever it says, nothing is recorded on a device that
/// is not switched on (docs/ui-log.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UiLog {
    /// Everything the log knows. No level holds a text.
    #[default]
    Full,
    /// For private content: without the position of a choice, without which entry of a list it was,
    /// without copy and paste.
    Strict,
    /// As `Strict`, and for an app whose keyboard is nobody's business: the page does not listen to
    /// a key, and nothing tells that somebody typed.
    NoKeys,
    /// This app never records and never asks.
    Off,
}

impl UiLog {
    fn level(self) -> Option<aba_core::uilog::Level> {
        use aba_core::uilog::Level;
        match self {
            UiLog::Full => Some(Level::Full),
            UiLog::Strict => Some(Level::Strict),
            UiLog::NoKeys => Some(Level::NoKeys),
            UiLog::Off => None,
        }
    }
}

/// Nothing inside is recorded by the usage log (0.13.0): no press, no key, no change. For what would
/// tell a secret by its place alone, such as an app's own number pad. A password field needs none. It
/// is `div.ui-quiet` and takes no part in the layout (`display: contents`).
///
/// ```ignore
/// <Quiet> <NumberPad /> </Quiet>
/// ```
#[component]
pub fn Quiet(children: Children) -> impl IntoView {
    view! { <div class="ui-quiet">{children()}</div> }
}

/// Facts that wait for the first frame, at most.
const EARLY: usize = 64;

/// The log of this page while it runs.
struct Log {
    level: aba_core::uilog::Level,
    asks: bool,
    /// A 403 was answered with a question already.
    asked: bool,
    begin: Start,
    began: f64,
    /// The session of the recorder that is still to begin.
    session: Option<Session>,
    /// `None` until the app has shown its first frame: the start line says how long that took.
    recorder: Option<Recorder>,
    early: Vec<(f64, Raw)>,
    lines: Vec<Line>,
    outbox: Outbox,
    /// When the outbox wants to be asked; `None` while nothing waits.
    outbox_due: Option<f64>,
    /// When it is due, and its number for `clearTimeout`.
    timer: Option<(f64, i32)>,
    /// The last time that was given out: the clock of a device can be set back.
    last: f64,
    watch: Watch,
}

/// What takes a listener or an observer off the page again.
type Ear = Box<dyn FnOnce()>;

thread_local! {
    static LOG: RefCell<Option<Log>> = const { RefCell::new(None) };
    static STARTED: Cell<bool> = const { Cell::new(false) };
    /// Apart from the log, so they can go also when the log itself is stuck.
    static EARS: RefCell<Vec<Ear>> = const { RefCell::new(Vec::new()) };
    /// Begins the log of an app that has to ask first.
    static BEGIN: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
    /// How long the app took to its first frame, once that is known.
    static USABLE: Cell<Option<u32>> = const { Cell::new(None) };
    /// What every timer calls: one function for good. One per timer would leave a dead one behind each
    /// time a timer is replaced, and the browser's clean-up of those runs a script in a page that has
    /// just gone into the page cache: Chrome then drops the page, and the step back loads it again.
    static RING: js_sys::Function =
        Closure::<dyn FnMut()>::new(|| enter(Log::rang)).into_js_value().unchecked_into();
}

/// `setTimeout` for the log; `None` when the browser has no timer to give.
fn ring_in(ms: f64) -> Option<i32> {
    let ms = ms.clamp(0.0, f64::from(i32::MAX)) as i32;
    RING.with(|ring| {
        web_sys::window()?
            .set_timeout_with_callback_and_timeout_and_arguments_0(ring, ms)
            .ok()
    })
}

fn clear_ring(timer: i32) {
    if let Some(window) = web_sys::window() {
        window.clear_timeout_with_handle(timer);
    }
}

/// Starts the usage log of an app without an [`AppFrame`](crate::AppFrame) (which calls this
/// itself). Call it once, in the app's root and before the widgets are built. A second call does
/// nothing, and neither does a call off the browser or on a device that is not switched on.
///
/// `routes`: the app's patterns, so that a line names a page `/recipes/:`; without them it is the
/// number of its entry in `nav`. `asks`: the app may ask its server whether this device records by
/// itself; only where every visitor is somebody the server knows.
pub fn start(
    routes: Option<UiRoutes>,
    level: UiLog,
    asks: bool,
    path: Signal<String>,
    nav: Signal<Vec<NavLink>>,
) {
    start_when(routes, level, asks, path, nav, None);
}

/// [`start`] for an app that is ready later: the load time runs until `ready` is true.
pub(crate) fn start_when(
    routes: Option<UiRoutes>,
    level: UiLog,
    asks: bool,
    path: Signal<String>,
    nav: Signal<Vec<NavLink>>,
    ready: Option<Signal<bool>>,
) {
    let Some(level) = level.level() else {
        return;
    };
    if !in_browser() || STARTED.replace(true) {
        return;
    }
    let route = move |path: &str| nav.with_untracked(|nav| page::page_of(routes, path, nav));
    let records = outbox::records();
    if !records {
        outbox::forget_if_off();
        let off = outbox::device_mark() == Some(Mark::Off);
        if off && asks {
            keep_off();
        }
        if off || !asks {
            return;
        }
    }
    let begin = move || {
        let page = path.try_with_untracked(|path| route(path));
        if page.is_some_and(|page| begin(page, level, asks).is_err()) {
            stop();
        }
    };
    if records {
        begin();
    } else {
        BEGIN.with_borrow_mut(|slot| *slot = Some(Box::new(begin)));
        request_animation_frame(|| spawn_local(asked()));
    }
    // The page changes, and the first frame of an app that is ready. Heard from the start, as an
    // answer may come later.
    Effect::new(move |before: Option<(String, bool)>| {
        let now = path.get();
        let (before, was_ready) = before.unwrap_or_else(|| (now.clone(), false));
        if before != now {
            let to = route(&now);
            enter(|log, t| log.went(t, to));
        }
        let ready = was_ready || ready.is_none_or(|ready| ready.get());
        if ready && !was_ready {
            request_animation_frame(|| {
                USABLE.set(Some(monotonic_ms() as u32));
                enter(|log, t| {
                    log.shown_first(t);
                    Ok(())
                });
            });
        }
        (now, ready)
    });
}

/// Asks the app's server whether this device records, and begins or goes on after a good answer.
async fn asked() {
    let taken = outbox::ask().await;
    let begin = BEGIN.with(|slot| slot.try_borrow_mut().ok().and_then(|mut slot| slot.take()));
    match begin {
        Some(begin) if taken => begin(),
        Some(_) => {}
        None => enter(|log, now| {
            if !taken {
                return Err(Over);
            }
            log.outbox.go_on();
            log.outbox_due = log.outbox.next_tick(now);
            Ok(())
        }),
    }
}

/// "Off" on this device does not run out while its apps are used.
fn keep_off() {
    let Some(host) = page::window()
        .ok()
        .and_then(|window| window.location().host().ok())
    else {
        return;
    };
    let secure = page::window()
        .ok()
        .and_then(|window| window.location().protocol().ok())
        .is_some_and(|protocol| protocol == "https:");
    if let Some(page) =
        document_of_page().and_then(|page| page.dyn_into::<web_sys::HtmlDocument>().ok())
    {
        for line in mark_lines(Mark::Off, &host, secure) {
            let _ = page.set_cookie(&line);
        }
    }
}

fn new_session() -> Session {
    Session::from_random((js_sys::Math::random() * 9_007_199_254_740_992.0) as u64)
}

/// The log begins on `page`: the outbox, the recorder, the listeners.
fn begin(page: aba_core::uilog::Route, level: aba_core::uilog::Level, asks: bool) -> Look<()> {
    let session = new_session();
    let Some(outbox) = Outbox::open(session) else {
        return Ok(());
    };
    let mut begin = Start::new(
        page,
        page::size()?,
        page::input()?,
        page::mode()?,
        page::loaded_how(),
    );
    begin.build = page::build_of();
    let now = now_ms();
    let log = Log {
        level,
        asks,
        asked: false,
        begin,
        began: now,
        session: Some(session),
        recorder: None,
        early: Vec::new(),
        lines: Vec::new(),
        outbox,
        outbox_due: None,
        timer: None,
        last: now,
        watch: Watch::new()?,
    };
    LOG.with_borrow_mut(|slot| *slot = Some(log));
    let ears = watch::listen(level)?;
    EARS.with_borrow_mut(|all| all.extend(ears));
    told::listen(|told, at| enter(|log, t| log.told(t, told, at)));
    // Late, or in a window nobody sees: no frame has to be waited for.
    enter(|log, t| {
        if USABLE.get().is_some() || page::document()?.hidden() {
            log.shown_first(t);
        }
        Ok(())
    });
    Ok(())
}

/// The one way into the running log. An error in `f`, or a log that is still busy because an earlier
/// call never came back, ends it for this page.
fn enter(f: impl FnOnce(&mut Log, f64) -> Look<()>) {
    let mut f = Some(f);
    guarded(&mut |log, now| f.take().map_or(Ok(()), |f| f(log, now)));
}

/// [`enter`] once in the program, and not once per caller.
fn guarded(f: &mut dyn FnMut(&mut Log, f64) -> Look<()>) {
    let fine = LOG.try_with(|slot| match slot.try_borrow_mut() {
        Err(_) => false,
        Ok(mut slot) => match slot.as_mut() {
            None => true,
            Some(log) => {
                let now = log.now();
                f(log, now).and_then(|()| log.settle(now)).is_ok()
            }
        },
    });
    if fine != Ok(true) {
        stop();
    }
}

/// Ends the log for this page. What waits on the device stays there for the next one.
fn stop() {
    let ears = EARS.try_with(|ears| {
        ears.try_borrow_mut()
            .map(|mut ears| std::mem::take(&mut *ears))
    });
    for ear in ears.into_iter().flatten().flatten() {
        ear();
    }
    let log = LOG.try_with(|slot| slot.try_borrow_mut().ok().and_then(|mut slot| slot.take()));
    if let Some((_, timer)) = log.ok().flatten().and_then(|log| log.timer) {
        clear_ring(timer);
    }
}

impl Log {
    fn now(&mut self) -> f64 {
        self.last = self.last.max(now_ms());
        self.last
    }

    /// Gives a fact to the recorder; what changed on the page before it goes first.
    fn feed(&mut self, now: f64, raw: Raw) {
        self.arrive();
        let Some(recorder) = &mut self.recorder else {
            self.early.push((now, raw));
            if self.early.len() >= EARLY {
                self.shown_first(now);
            }
            return;
        };
        for changed in watch::take_changes().into_iter().flatten() {
            recorder.feed(changed.min(now), Raw::Mutated, &mut self.lines);
        }
        recorder.feed(now, raw, &mut self.lines);
    }

    /// The first frame was drawn, or is not waited for any longer: the recorder begins.
    fn shown_first(&mut self, now: f64) {
        if self.recorder.is_some() {
            return;
        }
        self.begin.ms = USABLE.get();
        let session = self.session.take().unwrap_or_else(new_session);
        let mut recorder = Recorder::new(self.begin, session, self.level, self.began);
        for (t, raw) in std::mem::take(&mut self.early) {
            recorder.feed(t, raw, &mut self.lines);
        }
        recorder.tick(now, &mut self.lines);
        self.recorder = Some(recorder);
    }

    /// What every call ends with: lines go to the outbox, its answers are heard, the timer is set.
    fn settle(&mut self, now: f64) -> Look<()> {
        self.keep_lines(now)?;
        match self.outbox.ended() {
            None => {}
            Some(End::Unknown) => {
                self.outbox_due = None;
                if self.asks && !std::mem::replace(&mut self.asked, true) {
                    spawn_local(asked());
                }
            }
            Some(End::NeedsPress | End::Ended) => return Err(Over),
        }
        self.set_timer(now);
        Ok(())
    }

    /// Hands the written lines over; what had to go for them is counted.
    fn keep_lines(&mut self, now: f64) -> Look<()> {
        if self.lines.is_empty() {
            return Ok(());
        }
        let mut lost = 0;
        for line in self.lines.drain(..) {
            lost += self.outbox.push(&line);
        }
        if lost > 0
            && let Some(recorder) = &mut self.recorder
        {
            recorder.add_lost(lost);
        }
        // Switched off in another tab or app.
        if !outbox::records() {
            return Err(Over);
        }
        if self.outbox_due.is_none() {
            self.outbox_due = self.outbox.next_tick(now);
        }
        Ok(())
    }

    /// One timer, for whatever is due first. An earlier one that is set already stays: it looks again.
    fn set_timer(&mut self, now: f64) {
        let due = [
            self.recorder.as_ref().and_then(Recorder::next_tick),
            self.outbox_due,
            self.watch.next_look(),
        ];
        let Some(due) = due.into_iter().flatten().min_by(f64::total_cmp) else {
            return;
        };
        if let Some((set, timer)) = self.timer.take() {
            if set <= due {
                self.timer = Some((set, timer));
                return;
            }
            clear_ring(timer);
        }
        self.timer = ring_in((due - now).ceil()).map(|timer| (due, timer));
    }

    /// The timer's end.
    fn rang(&mut self, now: f64) -> Look<()> {
        let due = self.timer.take().map_or(now, |(due, _)| due);
        // That much time has passed, also on a device whose clock was set back meanwhile.
        self.last = now.max(due);
        let now = self.last;
        self.look(now)?;
        self.catch_up(now);
        if self.outbox_due.is_some_and(|due| due <= now) {
            self.keep_lines(now)?;
            self.outbox.tick(now);
            self.outbox_due = self.outbox.next_tick(now);
        }
        Ok(())
    }

    /// Writes what has rested long enough.
    fn catch_up(&mut self, now: f64) {
        self.arrive();
        if let Some(recorder) = &mut self.recorder {
            for changed in watch::take_changes().into_iter().flatten() {
                recorder.feed(changed.min(now), Raw::Mutated, &mut self.lines);
            }
            recorder.tick(now, &mut self.lines);
        }
    }

    /// The page is hidden: it may never be seen again, so everything goes out now.
    fn hidden(&mut self, now: f64) -> Look<()> {
        self.shown_first(now);
        self.feed(now, Raw::Hidden);
        self.keep_lines(now)?;
        self.outbox.leave();
        self.outbox_due = self.outbox.next_tick(now);
        Ok(())
    }

    /// The page goes: the session ends with it.
    fn leaves(&mut self, now: f64) -> Look<()> {
        self.shown_first(now);
        self.catch_up(now);
        if let Some(recorder) = &mut self.recorder {
            recorder.leave(now, &mut self.lines);
        }
        self.keep_lines(now)?;
        self.outbox.leave();
        Ok(())
    }

    /// The page came back out of the browser's page cache: a new session.
    fn comes_back(&mut self, now: f64) -> Look<()> {
        let session = new_session();
        self.outbox = Outbox::open(session).ok_or(Over)?;
        self.begin.win = page::size()?;
        self.began = now;
        self.session = Some(session);
        self.recorder = None;
        self.lines.clear();
        self.watch.forget_input();
        USABLE.set(None);
        self.shown_first(now);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_a_browser_nothing_starts() {
        let owner = Owner::new();
        owner.with(|| {
            start(
                None,
                UiLog::Full,
                true,
                Signal::stored("/".to_string()),
                Signal::stored(Vec::new()),
            );
        });
        assert!(!STARTED.get() && !told::on());
        assert!(LOG.with_borrow(Option::is_none));
    }

    #[test]
    fn quiet_is_one_element_with_its_class() {
        let html = Owner::new().with(|| view! { <Quiet><p>"1"</p></Quiet> }.to_html());
        assert!(html.contains("<div class=\"ui-quiet\"><p>1"), "{html}");
    }

    /// The code of a file without its tests, comments and doc comments.
    fn code(source: &str) -> String {
        let code = source.split("#[cfg(test)]").next().unwrap_or(source);
        code.lines()
            .map(|line| line.split("//").next().unwrap_or_default())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The functions of `code`, each with its body; what stands outside them has the name "".
    fn functions(code: &str) -> Vec<(String, String)> {
        let mut all = vec![(String::new(), String::new())];
        for line in code.lines() {
            let text = line.trim_start();
            let text = text.strip_prefix("pub(super) ").unwrap_or(text);
            if let Some(rest) = text.strip_prefix("fn ") {
                let own = rest.split(['(', '<']).next().unwrap_or_default();
                all.push((own.to_string(), String::new()));
            }
            if let Some((_, body)) = all.last_mut() {
                body.push_str(line);
                body.push('\n');
            }
        }
        all
    }

    #[test]
    fn what_could_hold_a_text_is_read_in_the_listed_functions_only() {
        // The names of "no text of a page can reach the log", and other ways to the same.
        const NAMES: [&str; 22] = [
            "text_content",
            "inner_text",
            "inner_html",
            "outer_html",
            "node_value",
            "value",
            "value_as_number",
            "aria-label",
            "title",
            "href",
            "id",
            "name",
            "alt",
            "placeholder",
            "class_name",
            "get_attribute",
            "message",
            "filename",
            "clipboard_data",
            "key",
            "as_string",
            "to_string",
        ];
        const LISTED: [&str; 8] = [
            "mark_of",
            "icon_of",
            "slider_tenth",
            "page_of",
            "timings",
            "build_of",
            "loaded_how",
            "fault_of",
        ];
        // It compares a key.
        const OTHERS: [&str; 1] = ["key_down"];
        let head = include_str!("page.rs")
            .split("use ")
            .next()
            .unwrap_or_default();
        for listed in LISTED.iter().filter(|f| **f != "timings") {
            assert!(
                head.contains(listed),
                "{listed} is not in the module's head"
            );
        }
        let mut seen = 0;
        for source in [include_str!("page.rs"), include_str!("watch.rs")] {
            for (function, body) in functions(&code(source)) {
                // The number of a wait, which the widget counts itself.
                let body = body.replace("id: wait", "");
                let words =
                    body.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'));
                for word in words.filter(|word| NAMES.contains(word)) {
                    seen += 1;
                    assert!(
                        LISTED.contains(&function.as_str()) || OTHERS.contains(&function.as_str()),
                        "{function} reads `{word}`"
                    );
                }
            }
        }
        assert!(seen >= 8, "the test reads the code: {seen}");
    }

    #[test]
    fn no_panic_is_written_into_the_capture() {
        for source in [
            include_str!("mod.rs"),
            include_str!("page.rs"),
            include_str!("watch.rs"),
        ] {
            let code = code(source);
            for bad in [".unwrap()", ".expect(", "panic!", "unreachable!", "todo!"] {
                assert!(!code.contains(bad), "{bad}");
            }
        }
    }
}

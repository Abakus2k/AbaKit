//! What waits on the device, and how it is sent (0.13.0): the half of the usage log between the
//! moment a line is written and the moment the server has it.
//!
//! **What is kept**, all in `localStorage`, and the same for the script of server pages:
//! - one entry per session, [`WAITING_PREFIX`] and the session, one line per text line;
//! - [`DAY_KEY`], `YYYY-MM-DD:<lines>` by the device's date: the lines written that day. A count
//!   above [`DAY_LINES`] says that the server answered 429 that day: nothing is written or sent
//!   until the date changes;
//! - [`PRESS_KEY`]: the server answered 409 at this address.
//!
//! **How it is sent:** `fetch` with `POST`, `keepalive` and the cookies, `text/plain`, never a
//! beacon; at most [`SEND_LINES`] lines and [`SEND_BYTES`] bytes, one request at a time, every
//! 30 s or at once from 50 lines. The entries of other sessions that nobody has written for a
//! minute go first, oldest first: that is how the lines of an evening without a connection arrive.
//! A copy that two pages send is dropped by the server.
//!
//! **What the answers do:** 204 takes exactly the sent lines off the entry; 403 stops sending for
//! this page and keeps the lines; 409 throws everything away and sets [`PRESS_KEY`]; 429 stops
//! until the next day; a 408, a 5xx and no answer keep the lines and try again after 30 s, 2 min,
//! then every 5 min, and at once when the connection is back; every other answer (404, a web page,
//! a redirect) stops sending for this page and keeps the lines.
//!
//! Only a [`Line`] gets in: no function here takes a text from another module.

use std::cell::RefCell;
use std::collections::HashSet;

use aba_core::uilog::{
    DAY_KEY, DAY_LINES, LOG_PATH, Line, Mark, PRESS_KEY, SEND_BYTES, SEND_LINES, STATE_PATH,
    Session, WAITING_BYTES, WAITING_PREFIX, mark,
};
use leptos::task::spawn_local;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

use crate::util::{capture_for_good, document_of_page, in_browser, now_ms};

/// The time between two sends.
const SEND_EVERY_MS: f64 = 30_000.0;
/// How soon a request that is on its way is looked after.
const ANSWER_MS: f64 = 5_000.0;
/// An entry of another session that no line was written to for this long belongs to nobody.
const LEFT_MS: f64 = 60_000.0;
/// The waits after a request without an answer; the last one again and again.
const RETRY_MS: [f64; 3] = [30_000.0, 120_000.0, 300_000.0];
/// What the receiver takes as one line at most; a longer one could never leave.
const LINE_BYTES: usize = 512;
/// How much more than it must a full storage lets go at once.
const SLACK_BYTES: usize = 4096;
/// Where a page switches recording on and off.
pub(crate) const ON_PATH: &str = "/aba/log/on";
pub(crate) const OFF_PATH: &str = "/aba/log/off";

/// How [`send_now`] ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sent {
    /// Nothing waits any more.
    All,
    /// No answer, or a server in trouble: the lines are kept and sent later.
    Kept,
    /// The server takes no lines here, or the device does not record: nothing more is sent now.
    Off,
}

/// Why sending ended for this page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum End {
    /// 403: the server does not know the device.
    Unknown,
    /// 409: at this address the device must be switched on by a press.
    NeedsPress,
    /// Every other end: an address without a receiver, or the log was forgotten here.
    Ended,
}

/// What this page knows about sending: one for the page, whoever sends.
#[derive(Debug, Default)]
struct Page {
    /// An outbox was opened.
    open: bool,
    /// The entry of the open outbox.
    own: Option<String>,
    ended: Option<End>,
    sending: bool,
    sent_at: f64,
    failures: usize,
    retry_at: f64,
    hears_online: bool,
}

thread_local! {
    static PAGE: RefCell<Page> = RefCell::new(Page::default());
}

/// The waiting lines of one page: one per page.
#[derive(Debug)]
pub struct Outbox {
    key: String,
}

impl Outbox {
    /// `None` without a mark that records, with `itself` and [`PRESS_KEY`], without
    /// `localStorage`, off a browser. A device that was switched off elsewhere since it last
    /// wrote here loses what waits ([`forget`]).
    pub(crate) fn open(session: Session) -> Option<Outbox> {
        let store = storage()?;
        match device_mark() {
            Some(Mark::Pressed) => {}
            Some(Mark::Itself) if !needs_press(&store) => {}
            Some(Mark::Itself) => return None,
            Some(Mark::Off) | None => {
                forget_if_off();
                return None;
            }
        }
        let key = format!("{WAITING_PREFIX}{}", session.as_str());
        let now = now_ms();
        let hears = PAGE.with_borrow_mut(|page| {
            page.open = true;
            page.own = Some(key.clone());
            page.sent_at = now;
            std::mem::replace(&mut page.hears_online, true)
        });
        if !hears {
            capture_for_good("online", |_| online());
        }
        // What other sessions left goes at once.
        if can_send(now) && next_batch(&store, now, false).is_some_and(|b| b.key != key) {
            start(&store, now);
        }
        Some(Outbox { key })
    }

    /// Keeps a line. Returns how many lines had to go for it (the caller counts them as lost): the
    /// oldest ones when more than [`WAITING_BYTES`] would wait or the storage is full, or the line
    /// itself when the day has its [`DAY_LINES`]. A page whose log has ended keeps nothing.
    pub(crate) fn push(&mut self, line: &Line) -> u32 {
        let ended = PAGE.with_borrow(|page| page.ended);
        if matches!(ended, Some(End::NeedsPress | End::Ended)) || !records() {
            return 0;
        }
        let Some(store) = storage() else {
            return 1;
        };
        let today = today();
        let count = day_count(store.get_item(DAY_KEY).ok().flatten().as_deref(), &today);
        if count >= DAY_LINES {
            return 1;
        }
        // The day's key first: an entry is never there without it.
        let _ = store.set_item(DAY_KEY, &format!("{today}:{}", count + 1));
        let mut own = store.get_item(&self.key).ok().flatten().unwrap_or_default();
        own.push_str(&line.write());
        own.push('\n');
        // The common case: there is room, so the entry is not taken apart.
        let fits = others_length(&store, &self.key) + own.len() <= WAITING_BYTES;
        let (lost, waits) = if fits && store.set_item(&self.key, &own).is_ok() {
            (0, own.matches('\n').count())
        } else {
            // What does not fit is far more than a request holds.
            (keep(&store, &self.key, lines_of(&own)), SEND_LINES)
        };
        let now = now_ms();
        if waits >= SEND_LINES && can_send(now) {
            start(&store, now);
        }
        lost
    }

    /// Call it at least every 5 s while lines wait, with `Date.now()`. Sends every 30 s, or at
    /// once from 50 lines.
    pub(crate) fn tick(&mut self, now: f64) {
        if !can_send(now) {
            return;
        }
        let Some(store) = storage() else {
            return;
        };
        let Some(batch) = next_batch(&store, now, false) else {
            return;
        };
        let since = now - PAGE.with_borrow(|page| page.sent_at);
        // A clock that was set back does not hold the lines for ever.
        if !(0.0..SEND_EVERY_MS).contains(&since) || batch.lines.len() + batch.rest >= SEND_LINES {
            start(&store, now);
        }
    }

    /// When [`tick`](Outbox::tick) has something to do next; `None` while nothing waits, and when
    /// nothing is sent any more.
    pub(crate) fn next_tick(&self, now: f64) -> Option<f64> {
        let store = storage()?;
        if keys(&store).is_empty() || day_full(&store) {
            return None;
        }
        PAGE.with_borrow(|page| match page.ended {
            Some(_) => None,
            // Its answer comes soon.
            None if page.sending => Some(now + ANSWER_MS),
            // A clock that was set back does not hold the lines for ever.
            None => Some(
                (page.sent_at + SEND_EVERY_MS)
                    .min(now + SEND_EVERY_MS)
                    .max(page.retry_at)
                    .max(now + 1_000.0),
            ),
        })
    }

    /// The page is hidden or goes: sends what waits, with `keepalive`. Does nothing while a
    /// request is on its way.
    pub(crate) fn leave(&mut self) {
        let now = now_ms();
        // The wait after a failed send does not count: this may be the page's last moment.
        PAGE.with_borrow_mut(|page| page.retry_at = 0.0);
        if can_send(now)
            && let Some(store) = storage()
        {
            start(&store, now);
        }
    }

    /// How sending ended for this page; `None` while it goes on.
    pub(crate) fn ended(&self) -> Option<End> {
        PAGE.with_borrow(|page| page.ended)
    }

    /// After [`End::Unknown`] and a good [`ask`]: sends again, what waits included.
    pub(crate) fn go_on(&mut self) {
        PAGE.with_borrow_mut(|page| {
            page.ended = None;
            page.failures = 0;
            page.retry_at = 0.0;
        });
        let now = now_ms();
        if can_send(now)
            && let Some(store) = storage()
        {
            start(&store, now);
        }
    }
}

/// What waits, all sessions of this address together.
pub fn waiting() -> u32 {
    let Some(store) = storage() else {
        return 0;
    };
    let lines: usize = keys(&store).iter().map(|key| read(&store, key).len()).sum();
    u32::try_from(lines).unwrap_or(u32::MAX)
}

/// Sends everything that waits at this address, now: what the "Send now" button does.
pub async fn send_now() -> Sent {
    let Some(store) = storage() else {
        return Sent::Off;
    };
    if !records() || day_full(&store) {
        return Sent::Off;
    }
    while PAGE.with_borrow(|page| page.sending) {
        sleep(50).await;
    }
    let Some(batch) = next_batch(&store, now_ms(), true) else {
        return Sent::All;
    };
    PAGE.with_borrow_mut(|page| {
        page.sending = true;
        page.sent_at = now_ms();
    });
    match drain(store.clone(), batch, true).await {
        Answer::Taken => {
            // The server took lines: whatever had stopped sending is over.
            PAGE.with_borrow_mut(|page| page.ended = None);
            if waiting() == 0 {
                Sent::All
            } else {
                Sent::Kept
            }
        }
        Answer::Retry => Sent::Kept,
        Answer::Unknown | Answer::NeedsPress | Answer::Full | Answer::Ended => Sent::Off,
    }
}

/// Removes everything the log keeps on this device at this address. An open [`Outbox`] keeps
/// nothing more for this page.
pub fn forget() {
    let Some(store) = storage() else {
        return;
    };
    for key in keys(&store) {
        let _ = store.remove_item(&key);
    }
    let _ = store.remove_item(DAY_KEY);
    let _ = store.remove_item(PRESS_KEY);
    PAGE.with_borrow_mut(|page| {
        if page.open {
            page.ended = Some(End::Ended);
        }
    });
}

/// A device that was switched off elsewhere since it last wrote here loses what waits
/// ([`forget`]). The day's key says that something was written.
pub(crate) fn forget_if_off() {
    let off = matches!(device_mark(), Some(Mark::Off) | None);
    let wrote = storage().is_some_and(|store| store.get_item(DAY_KEY).ok().flatten().is_some());
    if off && wrote {
        forget();
    }
}

/// Asks [`STATE_PATH`] once, and switches the device on when the server says the app may by
/// itself. `true`: lines of this device are taken here; [`PRESS_KEY`] is then gone. Everything
/// else, and no answer, is `false`, and nothing is written. Only for an app that may ask.
pub(crate) async fn ask() -> bool {
    let Some(store) = storage() else {
        return false;
    };
    let Some(state) = fetch_state("GET", STATE_PATH, None).await else {
        return false;
    };
    let taken = if !state.may {
        false
    } else if state.on {
        true
    } else if state.by_itself {
        fetch_state("POST", ON_PATH, Some("by=itself"))
            .await
            .is_some_and(|after| after.may)
    } else {
        false
    };
    if taken {
        let _ = store.remove_item(PRESS_KEY);
    }
    taken
}

/// Whether this device records at this address: the mark says so, and no press is needed.
pub(crate) fn records() -> bool {
    match device_mark() {
        Some(Mark::Pressed) => true,
        Some(Mark::Itself) => storage().is_some_and(|store| !needs_press(&store)),
        Some(Mark::Off) | None => false,
    }
}

/// Removes [`PRESS_KEY`]: the person has pressed "Start recording".
pub(crate) fn pressed() {
    if let Some(store) = storage() {
        let _ = store.remove_item(PRESS_KEY);
    }
}

/// The state of the receiver (docs/ui-log.md): what the section needs of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct State {
    pub(crate) may: bool,
    pub(crate) on: bool,
    pub(crate) by_itself: bool,
    pub(crate) today: u32,
    /// Milliseconds since 1970 of the last line.
    pub(crate) last: Option<f64>,
}

/// A request that answers with the state: `None` without an answer, and for an answer that is not
/// the state (a status other than 200, a web page).
pub(crate) async fn fetch_state(
    method: &'static str,
    path: &'static str,
    form: Option<&'static str>,
) -> Option<State> {
    let sent = form.map(|form| (form.to_string(), "application/x-www-form-urlencoded"));
    let response = request(method, path, sent, true).await.ok()?;
    if response.status() != 200 || response.redirected() {
        return None;
    }
    let text = JsFuture::from(response.text().ok()?)
        .await
        .ok()?
        .as_string()?;
    let json = js_sys::JSON::parse(&text).ok()?;
    let field = |name: &str| js_sys::Reflect::get(&json, &JsValue::from_str(name)).ok();
    let flag = |name: &str| field(name).and_then(|v| v.as_bool()).unwrap_or(false);
    Some(State {
        may: field("may")?.as_bool()?,
        on: flag("on"),
        by_itself: flag("by_itself"),
        today: field("today")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0)
            .max(0.0) as u32,
        last: field("last").and_then(|v| v.as_f64()),
    })
}

/// One request of the log to its own address, with the cookies. `body` with its content type;
/// `keepalive`, so a send outlives the page.
async fn request(
    method: &str,
    path: &str,
    body: Option<(String, &str)>,
    json: bool,
) -> Result<web_sys::Response, JsValue> {
    let window = web_sys::window().ok_or(JsValue::NULL)?;
    let init = web_sys::RequestInit::new();
    init.set_method(method);
    let headers = web_sys::Headers::new()?;
    if json {
        headers.append("Accept", "application/json")?;
    }
    if let Some((body, kind)) = &body {
        headers.append("Content-Type", kind)?;
        init.set_body(&JsValue::from_str(body));
    }
    init.set_headers(&headers);
    // Two members web-sys has no setter for without more features.
    let set =
        |name: &str, value: JsValue| js_sys::Reflect::set(&init, &JsValue::from_str(name), &value);
    set("credentials", JsValue::from_str("same-origin"))?;
    if method == "POST" {
        set("keepalive", JsValue::TRUE)?;
    } else {
        set("cache", JsValue::from_str("no-store"))?;
    }
    let request = web_sys::Request::new_with_str_and_init(path, &init)?;
    JsFuture::from(window.fetch_with_request(&request))
        .await?
        .dyn_into()
}

/// What the server said to a send.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Taken,
    Unknown,
    NeedsPress,
    Full,
    Retry,
    Ended,
}

fn answer_of(status: u16, redirected: bool) -> Answer {
    match status {
        _ if redirected => Answer::Ended,
        204 => Answer::Taken,
        403 => Answer::Unknown,
        409 => Answer::NeedsPress,
        429 => Answer::Full,
        408 | 500..=599 => Answer::Retry,
        _ => Answer::Ended,
    }
}

/// Whether a send may start now.
fn can_send(now: f64) -> bool {
    let free =
        PAGE.with_borrow(|page| page.ended.is_none() && !page.sending && now >= page.retry_at);
    free && records() && storage().is_some_and(|store| !day_full(&store))
}

/// Starts to send the next batch, when there is one. The batch is read now, so a line that comes
/// while the request is on its way waits for the next one.
fn start(store: &web_sys::Storage, now: f64) {
    let Some(batch) = next_batch(store, now, false) else {
        return;
    };
    PAGE.with_borrow_mut(|page| {
        page.sending = true;
        page.sent_at = now;
    });
    let store = store.clone();
    spawn_local(async move {
        drain(store, batch, false).await;
    });
}

/// Sends `batch` and what waited behind it, until nothing is left or an answer says to stop.
/// `page.sending` is set by the caller and cleared here.
async fn drain(store: web_sys::Storage, mut batch: Batch, everything: bool) -> Answer {
    let answer = loop {
        let mut body = batch.lines.join("\n");
        body.push('\n');
        let answer = match request("POST", LOG_PATH, Some((body, "text/plain")), false).await {
            Ok(response) => answer_of(response.status(), response.redirected()),
            Err(_) => Answer::Retry,
        };
        take(&store, answer, &batch);
        if answer != Answer::Taken || !records() || day_full(&store) {
            break answer;
        }
        // What waited when the batch was read goes now; what came since waits its turn.
        let own = PAGE.with_borrow(|page| page.own.clone());
        let more = everything || batch.rest > 0 || own.as_deref() != Some(&batch.key);
        match more
            .then(|| next_batch(&store, now_ms(), everything))
            .flatten()
        {
            Some(next) => batch = next,
            None => break answer,
        }
    };
    PAGE.with_borrow_mut(|page| page.sending = false);
    answer
}

/// What an answer does to what waits and to the page.
fn take(store: &web_sys::Storage, answer: Answer, batch: &Batch) {
    match answer {
        Answer::Taken => {
            PAGE.with_borrow_mut(|page| {
                page.failures = 0;
                page.retry_at = 0.0;
            });
            // Read again: the entry may have grown since.
            let sent: HashSet<&str> = batch.lines.iter().map(String::as_str).collect();
            let mut left = read(store, &batch.key);
            left.retain(|line| !sent.contains(line.as_str()));
            write(store, &batch.key, &left);
        }
        Answer::Unknown => end(End::Unknown),
        Answer::NeedsPress => {
            forget();
            let _ = store.set_item(PRESS_KEY, "1");
            end(End::NeedsPress);
        }
        Answer::Full => {
            let _ = store.set_item(DAY_KEY, &format!("{}:{}", today(), DAY_LINES + 1));
        }
        Answer::Retry => PAGE.with_borrow_mut(|page| {
            let wait = RETRY_MS[page.failures.min(RETRY_MS.len() - 1)];
            page.failures += 1;
            page.retry_at = now_ms() + wait;
        }),
        Answer::Ended => end(End::Ended),
    }
}

fn end(why: End) {
    PAGE.with_borrow_mut(|page| page.ended = Some(why));
}

/// The connection is back: what waits goes at once.
fn online() {
    PAGE.with_borrow_mut(|page| {
        page.failures = 0;
        page.retry_at = 0.0;
    });
    let now = now_ms();
    if can_send(now)
        && let Some(store) = storage()
    {
        start(&store, now);
    }
}

// ---- what waits -------------------------------------------------------------------------------

/// One session's entry.
#[derive(Debug, Clone, PartialEq)]
struct Entry {
    key: String,
    lines: Vec<String>,
    /// The time of its newest line.
    newest: u64,
}

impl Entry {
    fn new(key: String, lines: Vec<String>) -> Entry {
        // From the end: the newest line is the last that can be read.
        let newest = lines
            .iter()
            .rev()
            .find_map(|line| Line::read(line).ok())
            .map_or(0, |line| line.t());
        Entry { key, lines, newest }
    }
}

/// The lines of one request.
#[derive(Debug, PartialEq)]
struct Batch {
    key: String,
    lines: Vec<String>,
    /// How many lines of the entry stay behind.
    rest: usize,
}

/// The bytes of an entry with these lines.
fn size(lines: &[String]) -> usize {
    lines.iter().map(|line| line.len() + 1).sum()
}

/// The next request: of the entries that other sessions have left (with `everything`, of all other
/// entries) the oldest, and the page's own after them.
fn choose(mut entries: Vec<Entry>, own: Option<&str>, now: f64, everything: bool) -> Option<Batch> {
    entries.retain(|entry| {
        !entry.lines.is_empty()
            && (everything
                || own == Some(entry.key.as_str())
                || (entry.newest as f64) + LEFT_MS < now)
    });
    entries.sort_by_key(|entry| (own == Some(entry.key.as_str()), entry.newest));
    let mut entry = entries.into_iter().next()?;
    let mut bytes = 0;
    let taken = entry
        .lines
        .iter()
        .take(SEND_LINES)
        .take_while(|line| {
            bytes += line.len() + 1;
            bytes <= SEND_BYTES
        })
        .count();
    let rest = entry.lines.len() - taken;
    entry.lines.truncate(taken);
    Some(Batch {
        key: entry.key,
        lines: entry.lines,
        rest,
    })
}

/// [`choose`] from what is stored.
fn next_batch(store: &web_sys::Storage, now: f64, everything: bool) -> Option<Batch> {
    let entries = keys(store)
        .into_iter()
        .map(|key| {
            let lines = read(store, &key);
            Entry::new(key, lines)
        })
        .collect();
    let own = PAGE.with_borrow(|page| page.own.clone());
    choose(entries, own.as_deref(), now, everything)
}

/// Takes the oldest lines of the oldest entries until at least `free` bytes are gone. The last
/// line of the page's own entry is the one that is being kept: it stays. Returns how many went.
fn drop_oldest(entries: &mut [Entry], own: &str, free: usize) -> u32 {
    entries.sort_by_key(|entry| entry.newest);
    let (mut freed, mut gone) = (0, 0);
    for entry in entries {
        let keep = usize::from(entry.key == own);
        let mut drop = 0;
        while freed < free && drop + keep < entry.lines.len() {
            freed += entry.lines[drop].len() + 1;
            drop += 1;
        }
        entry.lines.drain(..drop);
        gone += u32::try_from(drop).unwrap_or(u32::MAX);
    }
    gone
}

/// Writes the page's entry `own` (its last line is the new one) when it did not fit: within [`WAITING_BYTES`] for all
/// entries together, and within what the storage takes. Returns how many lines went for it.
fn keep(store: &web_sys::Storage, key: &str, own: Vec<String>) -> u32 {
    let mut entries: Vec<Entry> = keys(store)
        .into_iter()
        .filter(|other| other != key)
        .map(|other| {
            let lines = read(store, &other);
            Entry::new(other, lines)
        })
        .collect();
    let new = own.last().map_or(0, |line| line.len() + 1);
    entries.push(Entry::new(key.to_string(), own));
    let total: usize = entries.iter().map(|entry| size(&entry.lines)).sum();
    // Over the limit a little more goes than must, so the next lines find room without this work.
    let mut free = match total.saturating_sub(WAITING_BYTES) {
        0 => 0,
        over => over + SLACK_BYTES,
    };
    let mut lost = 0;
    loop {
        let before: Vec<usize> = entries.iter().map(|entry| entry.lines.len()).collect();
        let gone = drop_oldest(&mut entries, key, free);
        lost += gone;
        // The others first: their room is what the page's own entry may need.
        for entry in entries.iter().filter(|entry| entry.key != key) {
            write(store, &entry.key, &entry.lines);
        }
        let mine = entries.iter().find(|entry| entry.key == key);
        if mine.is_some_and(|entry| write(store, key, &entry.lines)) {
            return lost;
        }
        // The storage is full: more has to go. When nothing can, the new line goes itself.
        free = new.max(4096);
        if gone == 0 && before.iter().sum::<usize>() <= 1 {
            let _ = store.remove_item(key);
            return lost + 1;
        }
    }
}

// ---- the browser ------------------------------------------------------------------------------

fn storage() -> Option<web_sys::Storage> {
    if !in_browser() {
        return None;
    }
    web_sys::window()?.local_storage().ok().flatten()
}

/// The keys of the waiting entries.
fn keys(store: &web_sys::Storage) -> Vec<String> {
    (0..store.length().unwrap_or(0))
        .filter_map(|i| store.key(i).ok().flatten())
        .filter(|key| key.starts_with(WAITING_PREFIX))
        .collect()
}

/// The lines of an entry. One that is too long to be a line of the log is not there.
fn read(store: &web_sys::Storage, key: &str) -> Vec<String> {
    lines_of(&store.get_item(key).ok().flatten().unwrap_or_default())
}

/// The lines of an entry's text.
fn lines_of(text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| !line.is_empty() && line.len() <= LINE_BYTES)
        .map(str::to_string)
        .collect()
}

/// The length of every entry but `own`.
fn others_length(store: &web_sys::Storage, own: &str) -> usize {
    keys(store)
        .iter()
        .filter(|key| *key != own)
        .map(|key| stored_length(store, key))
        .sum()
}

/// The length of a stored entry without copying it out of the browser (a line is ASCII).
fn stored_length(store: &web_sys::Storage, key: &str) -> usize {
    js_sys::Reflect::get(store, &JsValue::from_str(key))
        .ok()
        .and_then(|value| value.dyn_into::<js_sys::JsString>().ok())
        .map_or(0, |text| text.length() as usize)
}

/// Stores an entry, or removes it when it is empty. `false` when the storage refused.
fn write(store: &web_sys::Storage, key: &str, lines: &[String]) -> bool {
    if lines.is_empty() {
        return store.remove_item(key).is_ok();
    }
    let mut text = lines.join("\n");
    text.push('\n');
    store.set_item(key, &text).is_ok()
}

/// What the device's readable cookie says.
pub(crate) fn device_mark() -> Option<Mark> {
    let cookies = document_of_page()?
        .dyn_into::<web_sys::HtmlDocument>()
        .ok()?
        .cookie()
        .ok()?;
    mark(&cookies)
}

fn needs_press(store: &web_sys::Storage) -> bool {
    store.get_item(PRESS_KEY).ok().flatten().is_some()
}

/// The device's date, `YYYY-MM-DD`.
fn today() -> String {
    let now = js_sys::Date::new_0();
    format!(
        "{:04}-{:02}-{:02}",
        now.get_full_year(),
        now.get_month() + 1,
        now.get_date()
    )
}

/// The lines of the stored day count, 0 for another day.
fn day_count(stored: Option<&str>, today: &str) -> u32 {
    stored
        .and_then(|value| value.split_once(':'))
        .filter(|(day, _)| *day == today)
        .and_then(|(_, lines)| lines.parse().ok())
        .unwrap_or(0)
}

/// The server has said that the day is full.
fn day_full(store: &web_sys::Storage) -> bool {
    let stored = store.get_item(DAY_KEY).ok().flatten();
    day_count(stored.as_deref(), &today()) > DAY_LINES
}

async fn sleep(ms: i32) {
    let wait = js_sys::Promise::new(&mut |done, _| {
        if let Some(window) = web_sys::window() {
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&done, ms);
        }
    });
    let _ = JsFuture::from(wait).await;
}

/// The outbox for the gallery's test page, so a browser test can drive what the capture will.
/// Behind the feature `uilog-probe`, which no app turns on.
#[cfg(feature = "uilog-probe")]
#[doc(hidden)]
pub mod harness {
    use std::cell::RefCell;

    use aba_core::uilog::{Line, Session};

    use super::{End, Outbox};

    thread_local! {
        static OPEN: RefCell<Option<Outbox>> = const { RefCell::new(None) };
    }

    fn with<T: Default>(f: impl FnOnce(&mut Outbox) -> T) -> T {
        OPEN.with_borrow_mut(|open| open.as_mut().map(f).unwrap_or_default())
    }

    pub fn now() -> u64 {
        crate::util::now_ms() as u64
    }

    pub fn open(session: Session) -> bool {
        let outbox = Outbox::open(session);
        let opened = outbox.is_some();
        OPEN.with_borrow_mut(|open| *open = outbox);
        opened
    }

    pub fn push(line: &Line) -> u32 {
        with(|outbox| outbox.push(line))
    }

    pub fn tick(now: u64) {
        with(|outbox| outbox.tick(now as f64));
    }

    pub fn leave() {
        with(Outbox::leave);
    }

    pub fn ended() -> &'static str {
        match with(|outbox| outbox.ended()) {
            None => "",
            Some(End::Unknown) => "unknown",
            Some(End::NeedsPress) => "needs-press",
            Some(End::Ended) => "ended",
        }
    }

    pub fn go_on() {
        with(Outbox::go_on);
    }

    pub async fn ask() -> bool {
        super::ask().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: f64 = 1_800_000_000_000.0;

    fn line(t: u64, n: u32) -> String {
        format!(r#"{{"t":{t},"s":"abc123","n":{n},"e":"away","p":"/week","ms":6000}}"#)
    }

    fn entry(key: &str, newest: u64, lines: usize) -> Entry {
        Entry::new(
            key.to_string(),
            (1..=lines as u32).map(|n| line(newest, n)).collect(),
        )
    }

    #[test]
    fn what_other_sessions_left_goes_first_oldest_first_and_the_page_s_own_after_it() {
        let now = NOW as u64;
        let entries = vec![
            entry("own", now - 500_000, 1),
            entry("younger", now - 100_000, 2),
            entry("older", now - 200_000, 3),
            entry("alive", now - 59_000, 4),
        ];
        let first = choose(entries.clone(), Some("own"), NOW, false).expect("a batch");
        assert_eq!((first.key.as_str(), first.lines.len()), ("older", 3));
        let rest: Vec<Entry> = entries
            .iter()
            .filter(|e| e.key != "older" && e.key != "younger")
            .cloned()
            .collect();
        let own = choose(rest.clone(), Some("own"), NOW, false).expect("the own entry");
        assert_eq!(own.key, "own");
        // Somebody may still be writing the other: it goes only when all is asked for.
        let all = choose(rest, Some("own"), NOW, true).expect("the living one");
        assert_eq!(all.key, "alive");
    }

    #[test]
    fn a_request_holds_fifty_lines_and_sixteen_kib_at_most() {
        let many = choose(vec![entry("own", 0, 120)], Some("own"), NOW, false).expect("a batch");
        assert_eq!((many.lines.len(), many.rest), (50, 70));
        let long = vec!["x".repeat(500); 50];
        let batch = choose(
            vec![Entry::new("own".into(), long)],
            Some("own"),
            NOW,
            false,
        )
        .expect("a batch");
        assert_eq!(batch.lines.len(), SEND_BYTES / 501);
        assert!(size(&batch.lines) <= SEND_BYTES);
        assert_eq!(batch.lines.len() + batch.rest, 50);
        assert_eq!(choose(Vec::new(), Some("own"), NOW, true), None);
    }

    #[test]
    fn the_oldest_lines_of_the_oldest_entry_go_and_the_new_line_stays() {
        let t = NOW as u64;
        let mut entries = vec![
            entry("own", t + 30, 3),
            entry("old", t + 10, 2),
            entry("mid", t + 20, 2),
        ];
        let one = entries[1].lines[0].len() + 1;
        assert_eq!(drop_oldest(&mut entries, "own", one + 1), 2);
        let left: Vec<(&str, usize)> = entries
            .iter()
            .map(|e| (e.key.as_str(), e.lines.len()))
            .collect();
        assert_eq!(left, [("old", 0), ("mid", 2), ("own", 3)]);
        assert_eq!(drop_oldest(&mut entries, "own", 0), 0);
        // Everything but the line that is being kept.
        assert_eq!(drop_oldest(&mut entries, "own", usize::MAX), 4);
        assert_eq!(entries[2].lines, [line(t + 30, 3)]);
    }

    #[test]
    fn the_day_count_is_of_today_only() {
        assert_eq!(day_count(None, "2026-12-24"), 0);
        assert_eq!(day_count(Some("2026-12-24:17"), "2026-12-24"), 17);
        assert_eq!(day_count(Some("2026-12-23:17"), "2026-12-24"), 0);
        assert_eq!(day_count(Some("rubbish"), "2026-12-24"), 0);
    }

    #[test]
    fn every_answer_has_its_word() {
        for (status, redirected, answer) in [
            (204, false, Answer::Taken),
            (204, true, Answer::Ended),
            (200, false, Answer::Ended),
            (403, false, Answer::Unknown),
            (409, false, Answer::NeedsPress),
            (429, false, Answer::Full),
            (404, false, Answer::Ended),
            (413, false, Answer::Ended),
            (408, false, Answer::Retry),
            (500, false, Answer::Retry),
            (503, false, Answer::Retry),
        ] {
            assert_eq!(
                answer_of(status, redirected),
                answer,
                "{status} {redirected}"
            );
        }
    }

    #[test]
    fn off_a_browser_nothing_is_kept_and_nothing_counts() {
        assert!(Outbox::open(Session::from_random(1)).is_none());
        assert_eq!(waiting(), 0);
        assert!(!records());
        forget();
    }

    /// Only a `Line` gets in: no function another module can call takes a text.
    #[test]
    fn no_function_takes_a_text_from_another_module() {
        let source = include_str!("outbox.rs");
        let code = source.split("#[cfg(test)]").next().unwrap_or(source);
        let mut signature = String::new();
        let mut seen = 0;
        for line in code.lines().map(str::trim) {
            let public = line.starts_with("pub ") || line.starts_with("pub(crate) ");
            if public && line.contains("fn ") {
                signature = line.to_string();
            } else if !signature.is_empty() {
                signature.push_str(line);
            }
            if !signature.is_empty() && (line.ends_with('{') || line.ends_with(';')) {
                let parameters = signature.split("->").next().unwrap_or("");
                // A `'static` text is one this crate wrote itself (a method, a path).
                let parameters = parameters.replace("&'static str", "");
                assert!(
                    !parameters.contains("str") && !parameters.contains("String"),
                    "{signature}"
                );
                seen += 1;
                signature.clear();
            }
        }
        assert!(seen >= 10, "the test reads the signatures: {seen}");
    }
}

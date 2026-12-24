//! 0.13.0: what waits on the device, how it is sent, and the settings section of the usage log, in
//! headless Chrome against the receiver of the test server (`/aba/log`). The pages are
//! `/flows/usage-log-outbox` (buttons that do what the capture will) and `/flows/usage-log-section`.

use std::io::{Read, Write};
use std::net::TcpStream;

use aba_browser_tests::uilog_demo::{sends, stored};
use aba_browser_tests::{Session, View, js_string};

const EN: View = View::phone().lang("en");
const OUTBOX: &str = "/flows/usage-log-outbox";
const SECTION: &str = "/flows/usage-log-section";
/// The log's section on the settings page.
const LOG: &str = "section.settings-section:has(.uilog-send)";

/// A `POST` to the test server that does not go through the page, so it also works offline.
fn post(s: &Session, path: &str) {
    let url = s.url("");
    let host = url.trim_start_matches("http://").trim_end_matches('/');
    let mut stream = TcpStream::connect(host).expect("the test server");
    write!(
        stream,
        "POST {path} HTTP/1.1\r\nHost: {host}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    )
    .expect("the request");
    let mut answer = String::new();
    stream.read_to_string(&mut answer).expect("the answer");
    assert!(answer.starts_with("HTTP/1.1 204"), "{path}: {answer}");
}

/// What `/aba/log` and `/aba/log/state` answer from now on; `real` is the receiver again.
fn answer(s: &Session, status: &str) {
    post(s, &format!("/__harness/uilog/answer?status={status}"));
}

fn people(s: &Session, n: &str) {
    post(s, &format!("/__harness/uilog/people?n={n}"));
}

/// Waits until `check` says yes (the server's side of a test has no condition in the page).
#[track_caller]
fn until(s: &Session, what: &str, mut check: impl FnMut() -> bool) {
    for _ in 0..200 {
        if check() {
            return;
        }
        s.sleep_ms(50);
    }
    panic!("{what}: not within 10 s");
}

/// The lines the receiver keeps, once there are `count` of them.
#[track_caller]
fn stored_when(s: &Session, count: usize) -> Vec<String> {
    let url = s.url("");
    until(s, &format!("{count} lines stored"), || {
        stored(&url).len() >= count
    });
    let lines = stored(&url);
    assert_eq!(lines.len(), count, "{lines:#?}");
    lines
}

fn sent(s: &Session) -> u32 {
    sends(&s.url(""))
}

// The server has a send's lines, and has counted it, before the page has its answer. Until the
// page has it, it takes no line off and starts no second request. A test that goes on to act
// waits for what the answer does, not only for what the server saw.

/// Waits until the page has taken what a send delivered: `left` lines wait then.
#[track_caller]
fn heard(s: &Session, left: usize) {
    s.wait_until(
        &format!(
            "Object.keys(localStorage).filter(k => k.startsWith('aba-uilog:')) \
             .flatMap(k => localStorage.getItem(k).split('\\n').filter(Boolean)).length === {left}"
        ),
        10_000,
    );
}

/// Waits until this page has the answers to `sends` of its sends: for an error answer, which takes
/// no line and changes nothing the page shows. The browser lists a request once its answer is there.
#[track_caller]
fn answers_heard(s: &Session, sends: u32) {
    s.wait_until(
        &format!(
            "performance.getEntriesByType('resource')\
             .filter(e => e.name.endsWith('/aba/log')).length === {sends}"
        ),
        10_000,
    );
}

/// Holds the answers of the sends from now on back, so that a test that does not wait for one
/// fails every time, not once in many runs.
fn hold_answers(s: &Session, ms: u32) {
    post(s, &format!("/__harness/uilog/hold?ms={ms}"));
}

/// The number of a stored line.
fn n_of(line: &str) -> u32 {
    let rest = line.split_once("\"n\":").expect("a line").1;
    rest.split(',')
        .next()
        .and_then(|n| n.parse().ok())
        .expect("n")
}

/// Switches the device on by a press, as "Start recording" does.
fn record(s: &Session) {
    let status: u16 = s.eval(
        "fetch('/aba/log/on', {method: 'POST', headers: {'Accept': 'application/json', \
         'Content-Type': 'application/x-www-form-urlencoded'}}).then(r => r.status)",
    );
    assert_eq!(status, 200);
    assert!(cookies(s).contains("aba_uilog=on"), "{}", cookies(s));
}

fn cookies(s: &Session) -> String {
    s.eval("document.cookie")
}

/// Every key of the log in `localStorage`.
fn keys(s: &Session) -> Vec<String> {
    s.eval("Object.keys(localStorage).filter(k => k.startsWith('aba-uilog')).sort()")
}

/// The numbers of the lines that wait, by entry, in the order of the entries' keys.
fn waiting(s: &Session) -> Vec<Vec<u32>> {
    s.eval(
        "Object.keys(localStorage).filter(k => k.startsWith('aba-uilog:')).sort() \
         .map(k => localStorage.getItem(k).split('\\n').filter(Boolean).map(l => JSON.parse(l).n))",
    )
}

fn set(s: &Session, id: &str, value: u64) {
    let _: bool = s.eval(&format!(
        "(() => {{ const e = document.getElementById({}); e.value = {}; \
         e.dispatchEvent(new Event('input', {{bubbles: true}})); return true; }})()",
        js_string(id),
        js_string(&value.to_string())
    ));
}

fn press(s: &Session, id: &str) {
    s.click(&format!("#{id}"));
}

fn out(s: &Session, name: &str) -> String {
    s.text(&format!("[data-out='{name}']"))
}

#[track_caller]
fn wait_out(s: &Session, name: &str, value: &str) {
    s.wait_until(
        &format!(
            "document.querySelector(\"[data-out='{name}']\").textContent === {}",
            js_string(value)
        ),
        5000,
    );
}

/// Opens the outbox of a session.
fn open_outbox(s: &Session, seed: u64) {
    set(s, "ob-seed", seed);
    press(s, "ob-open");
    wait_out(s, "opened", "true");
}

fn push(s: &Session, lines: u64) {
    set(s, "ob-count", lines);
    press(s, "ob-push");
}

/// A tick of the outbox, `ahead` ms from now.
fn tick(s: &Session, ahead: u64) {
    set(s, "ob-ahead", ahead);
    press(s, "ob-tick");
}

/// A page with a device that records and an open outbox.
fn recording() -> Session {
    let mut s = Session::new();
    s.open(OUTBOX, EN);
    record(&s);
    open_outbox(&s, 1);
    s
}

// ---- the outbox -------------------------------------------------------------------------------

#[test]
fn a_204_takes_exactly_the_sent_lines_and_a_line_that_comes_meanwhile_stays() {
    let s = recording();
    push(&s, 3);
    // Nothing goes before 30 s have passed.
    tick(&s, 5_000);
    s.sleep_ms(300);
    assert_eq!(sent(&s), 0);
    // The fourth line is written while the three are on their way.
    set(&s, "ob-ahead", 31_000);
    hold_answers(&s, 500);
    press(&s, "ob-tick-push");
    stored_when(&s, 3);
    heard(&s, 1);
    s.sleep_ms(300);
    assert_eq!(waiting(&s), [vec![4]]);
    assert_eq!(sent(&s), 1);
    tick(&s, 62_000);
    let lines = stored_when(&s, 4);
    assert_eq!(
        lines.iter().map(|l| n_of(l)).collect::<Vec<_>>(),
        [1, 2, 3, 4]
    );
    s.wait_until(
        "!Object.keys(localStorage).some(k => k.startsWith('aba-uilog:'))",
        5000,
    );
    // Nothing waits: a tick asks nothing.
    tick(&s, 200_000);
    s.sleep_ms(300);
    assert_eq!(sent(&s), 2);
    s.assert_clean();
}

#[test]
fn fifty_lines_go_at_once_and_a_request_holds_fifty() {
    let s = recording();
    push(&s, 49);
    s.sleep_ms(300);
    assert_eq!(sent(&s), 0);
    // The fiftieth sends at once, without a tick.
    hold_answers(&s, 500);
    push(&s, 1);
    stored_when(&s, 50);
    assert_eq!(sent(&s), 1);
    heard(&s, 0);
    // 120 more in one go: fifty leave with the fiftieth, the rest waits for the next send.
    push(&s, 120);
    stored_when(&s, 100);
    heard(&s, 70);
    s.sleep_ms(300);
    assert_eq!(sent(&s), 2);
    assert_eq!(waiting(&s)[0].len(), 70);
    // A tick sends what waits from fifty on, batch after batch.
    tick(&s, 0);
    let lines = stored_when(&s, 170);
    assert_eq!(
        lines.iter().map(|l| n_of(l)).collect::<Vec<_>>(),
        (1..=170).collect::<Vec<_>>()
    );
    assert_eq!(sent(&s), 4);
    s.assert_clean();
}

#[test]
fn a_page_that_goes_sends_what_waits() {
    let s = recording();
    push(&s, 2);
    press(&s, "ob-leave");
    stored_when(&s, 2);
    s.assert_clean();
}

#[test]
fn a_403_and_an_address_without_a_receiver_end_sending_and_keep_the_lines() {
    let mut s = Session::new();
    for (seed, status) in [(1, "403"), (2, "404"), (3, "html")] {
        answer(&s, "real");
        s.open(OUTBOX, EN);
        record(&s);
        open_outbox(&s, seed);
        push(&s, 2);
        answer(&s, status);
        let before = sent(&s);
        hold_answers(&s, 500);
        tick(&s, 31_000);
        until(&s, "the send", || sent(&s) == before + 1);
        // The page says how it ended once it has the answer; it shows that when it is asked.
        let why = if status == "403" { "unknown" } else { "ended" };
        until(&s, why, || {
            press(&s, "ob-read");
            out(&s, "ended") == why
        });
        assert_eq!(waiting(&s), [vec![1, 2]], "{status}");
        // No further send from this page.
        tick(&s, 700_000);
        s.sleep_ms(300);
        assert_eq!(sent(&s), before + 1, "{status}");
        // An unknown device still keeps lines, to send them after it has asked; an address
        // without a receiver keeps nothing more.
        push(&s, 1);
        let kept = if status == "403" { 3 } else { 2 };
        assert_eq!(waiting(&s)[0].len(), kept, "{status}");
        assert_eq!(out(&s, "lost"), "0");
        if status == "403" {
            answer(&s, "real");
            press(&s, "ob-go-on");
            stored_when(&s, 3);
            press(&s, "ob-read");
            wait_out(&s, "ended", "");
        }
        let _: bool = s.eval("(() => { localStorage.clear(); return true; })()");
    }
}

#[test]
fn a_500_keeps_the_lines_and_tries_again_later_and_later() {
    let s = recording();
    push(&s, 2);
    answer(&s, "500");
    hold_answers(&s, 500);
    tick(&s, 31_000);
    until(&s, "the first try", || sent(&s) == 1);
    answers_heard(&s, 1);
    assert_eq!(waiting(&s), [vec![1, 2]]);
    press(&s, "ob-read");
    wait_out(&s, "ended", "");
    // Not before 30 s have passed.
    tick(&s, 20_000);
    s.sleep_ms(300);
    assert_eq!(sent(&s), 1);
    // (The tick's clock runs ahead of the page's, so each try asks further ahead.)
    tick(&s, 62_000);
    until(&s, "the second try", || sent(&s) == 2);
    answers_heard(&s, 2);
    // The third not before 2 minutes, however often the outbox is asked.
    tick(&s, 100_000);
    s.sleep_ms(300);
    assert_eq!(sent(&s), 2);
    tick(&s, 121_000);
    until(&s, "the third try", || sent(&s) == 3);
    answers_heard(&s, 3);
    // Then every 5 minutes.
    tick(&s, 290_000);
    s.sleep_ms(300);
    assert_eq!(sent(&s), 3);
    answer(&s, "real");
    tick(&s, 301_000);
    stored_when(&s, 2);
    s.wait_until(
        "!Object.keys(localStorage).some(k => k.startsWith('aba-uilog:'))",
        5000,
    );
}

#[test]
fn a_429_stops_until_the_date_changes() {
    let s = recording();
    push(&s, 2);
    answer(&s, "429");
    hold_answers(&s, 500);
    tick(&s, 31_000);
    until(&s, "the send", || sent(&s) == 1);
    answers_heard(&s, 1);
    answer(&s, "real");
    // Nothing is written and nothing sent for the rest of the day.
    push(&s, 1);
    wait_out(&s, "lost", "1");
    assert_eq!(waiting(&s), [vec![1, 2]]);
    tick(&s, 700_000);
    press(&s, "ob-leave");
    press(&s, "ob-send");
    wait_out(&s, "answered", "off");
    s.sleep_ms(300);
    assert_eq!(sent(&s), 1);
    // The day's key holds the date: another day sends again.
    let _: bool = s.eval(
        "(() => { localStorage.setItem('aba-uilog.day', '2000-01-01:10001'); return true; })()",
    );
    tick(&s, 700_000);
    stored_when(&s, 2);
}

#[test]
fn the_day_has_ten_thousand_lines() {
    let s = recording();
    push(&s, 1);
    let _: bool = s.eval(
        "(() => { const k = 'aba-uilog.day'; \
         localStorage.setItem(k, localStorage.getItem(k).split(':')[0] + ':9999'); return true; })()",
    );
    push(&s, 2);
    wait_out(&s, "lost", "1");
    assert_eq!(waiting(&s), [vec![1, 2]]);
    // What was written before is still sent.
    tick(&s, 31_000);
    stored_when(&s, 2);
}

#[test]
fn a_409_throws_everything_away_and_asks_for_a_press() {
    let mut s = recording();
    push(&s, 2);
    // Another page's lines of this address.
    let _: bool = s.eval(
        "(() => { localStorage.setItem('aba-uilog:zzzzzz', \
         localStorage.getItem(Object.keys(localStorage).find(k => k.startsWith('aba-uilog:')))); \
         return true; })()",
    );
    answer(&s, "409");
    tick(&s, 31_000);
    until(&s, "the send", || sent(&s) == 1);
    s.wait_until("localStorage.getItem('aba-uilog.press') === '1'", 5000);
    assert_eq!(keys(&s), ["aba-uilog.press"]);
    press(&s, "ob-read");
    wait_out(&s, "ended", "needs-press");
    push(&s, 1);
    assert_eq!(keys(&s), ["aba-uilog.press"]);
    assert_eq!(out(&s, "lost"), "0");
    // A mark that a press made still records here; one the page made itself does not.
    s.reload();
    s.wait_until(
        "document.documentElement.dataset.galleryReady === '1'",
        20_000,
    );
    open_outbox(&s, 2);
    let _: bool =
        s.eval("(() => { document.cookie = 'aba_uilog=itself; Path=/'; return true; })()");
    press(&s, "ob-open");
    wait_out(&s, "opened", "false");
    assert_eq!(keys(&s), ["aba-uilog.press"]);
}

#[test]
fn offline_lines_wait_survive_a_reload_and_arrive_once_and_in_order() {
    let mut s = recording();
    s.offline(true);
    // An evening without a connection: written two minutes ago.
    set(&s, "ob-age", 120_000);
    push(&s, 120);
    s.sleep_ms(500);
    assert_eq!(waiting(&s)[0].len(), 120);
    assert_eq!(sent(&s), 0);
    // The connection comes back to a server that is in trouble, and the page is loaded again.
    answer(&s, "500");
    s.offline(false);
    until(&s, "the send at once when back online", || sent(&s) >= 1);
    s.sleep_ms(300);
    s.reload();
    s.wait_until(
        "document.documentElement.dataset.galleryReady === '1'",
        20_000,
    );
    assert_eq!(waiting(&s)[0].len(), 120);
    let before = sent(&s);
    answer(&s, "real");
    // The new page's own session takes over what the old one left, at once.
    open_outbox(&s, 2);
    until(&s, "the takeover", || sent(&s) > before);
    let lines = stored_when(&s, 120);
    assert_eq!(
        lines.iter().map(|l| n_of(l)).collect::<Vec<_>>(),
        (1..=120).collect::<Vec<_>>()
    );
    s.wait_until(
        "!Object.keys(localStorage).some(k => k.startsWith('aba-uilog:'))",
        5000,
    );
    assert_eq!(sent(&s), before + 3, "fifty, fifty and twenty");
}

#[test]
fn what_another_session_wrote_a_moment_ago_is_left_alone() {
    let mut s = recording();
    push(&s, 2);
    s.reload();
    s.wait_until(
        "document.documentElement.dataset.galleryReady === '1'",
        20_000,
    );
    open_outbox(&s, 2);
    tick(&s, 31_000);
    s.sleep_ms(300);
    // It may be another tab that is still writing.
    assert_eq!(sent(&s), 0);
    // A minute after its newest line it belongs to nobody.
    tick(&s, 61_000);
    stored_when(&s, 2);
}

#[test]
fn at_most_256_kib_wait_and_the_oldest_lines_go() {
    let mut s = recording();
    s.offline(true);
    push(&s, 1);
    // An entry that another session left, older than everything.
    let _: bool = s.eval(
        "(() => { const line = localStorage.getItem(Object.keys(localStorage) \
         .find(k => k.startsWith('aba-uilog:'))).replace(/\"t\":\\d+/, '\"t\":1700000000000') \
         .replace(/\"s\":\"[a-z0-9]+\"/, '\"s\":\"zzzzzz\"'); \
         localStorage.clear(); \
         localStorage.setItem('aba-uilog:zzzzzz', line.repeat(100)); return true; })()",
    );
    open_outbox(&s, 1);
    set(&s, "ob-long", 1);
    // About 320 KB, in portions that fit the harness's time.
    for _ in 0..8 {
        push(&s, 200);
    }
    let (bytes, lines, first, last): (usize, usize, u32, u32) = s.eval(
        "(() => { const keys = Object.keys(localStorage).filter(k => k.startsWith('aba-uilog:')); \
         const all = keys.map(k => localStorage.getItem(k)); \
         const mine = localStorage.getItem(keys.find(k => k !== 'aba-uilog:zzzzzz')) \
           .split('\\n').filter(Boolean).map(l => JSON.parse(l).n); \
         return [all.reduce((n, v) => n + v.length, 0), \
           all.reduce((n, v) => n + v.split('\\n').filter(Boolean).length, 0), \
           mine[0], mine[mine.length - 1]]; })()",
    );
    assert!(bytes <= 256 * 1024, "{bytes}");
    assert!(bytes > 250 * 1024, "{bytes}: more went than had to");
    assert!(
        !keys(&s).contains(&"aba-uilog:zzzzzz".to_string()),
        "the oldest entry goes first"
    );
    // The newest are there, without a gap, and every line that went was counted.
    assert_eq!(last, 1600);
    assert_eq!(lines as u32, last - first + 1);
    let lost: usize = out(&s, "lost").parse().expect("a number");
    assert_eq!(lost + lines, 100 + 1600);
}

#[test]
fn a_full_storage_gives_up_old_lines_and_never_fails() {
    let mut s = recording();
    s.offline(true);
    set(&s, "ob-long", 1);
    push(&s, 100);
    // Something else of the app fills the storage to the brim.
    let _: bool = s.eval(
        "(() => { let chunk = 'x'.repeat(1 << 20), n = 0; \
         while (chunk.length > 8) { try { localStorage.setItem('full-' + n++, chunk); } \
         catch (e) { chunk = chunk.slice(0, chunk.length >> 1); } } return true; })()",
    );
    push(&s, 100);
    let lines = waiting(&s);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].last(), Some(&200), "the newest line is kept");
    let lost: usize = out(&s, "lost").parse().expect("a number");
    assert!(lost > 0, "lines had to go");
    assert_eq!(lost + lines[0].len(), 200);
    s.assert_clean_except(&["net::ERR_INTERNET_DISCONNECTED"]);
}

#[test]
fn two_tabs_of_one_address_lose_nothing() {
    let s = recording();
    press(&s, "ob-second");
    let _: bool = s.eval("(() => { window.__second = window.open('', 'second'); return true; })()");
    s.wait_until(
        "__second.document.documentElement.dataset.galleryReady === '1'",
        20_000,
    );
    let second = |id: &str, value: Option<u64>| {
        let act = match value {
            Some(v) => format!(
                "e.value = '{v}'; e.dispatchEvent(new __second.Event('input', {{bubbles: true}}));"
            ),
            None => "e.click();".to_string(),
        };
        let _: bool = s.eval(&format!(
            "(() => {{ const e = __second.document.getElementById('{id}'); {act} return true; }})()"
        ));
    };
    second("ob-seed", Some(2));
    second("ob-open", None);
    // Both write in turns, the server is in trouble, and both try.
    answer(&s, "500");
    for _ in 0..3 {
        push(&s, 2);
        second("ob-count", Some(3));
        second("ob-push", None);
    }
    tick(&s, 31_000);
    second("ob-ahead", Some(31_000));
    second("ob-tick", None);
    until(&s, "both tries", || sent(&s) == 2);
    s.sleep_ms(300);
    let mut counts: Vec<usize> = waiting(&s).iter().map(Vec::len).collect();
    counts.sort_unstable();
    assert_eq!(counts, [6, 9]);
    answer(&s, "real");
    // Both send everything at the same moment; the server drops the second copies.
    press(&s, "ob-send");
    second("ob-send", None);
    let lines = stored_when(&s, 15);
    let mut seen: Vec<(String, u32)> = lines
        .iter()
        .map(|line| {
            let session = line.split_once("\"s\":\"").expect("a session").1;
            (session[..6].to_string(), n_of(line))
        })
        .collect();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 15, "{lines:#?}");
    s.wait_until(
        "!Object.keys(localStorage).some(k => k.startsWith('aba-uilog:'))",
        5000,
    );
}

/// How many requests to the log this page has made.
fn asked(s: &Session) -> u32 {
    s.eval(
        "performance.getEntriesByType('resource').filter(e => e.name.includes('/aba/log')).length",
    )
}

#[test]
fn without_the_mark_and_with_off_nothing_is_kept_and_nothing_is_asked() {
    let mut s = Session::new();
    s.open(OUTBOX, EN);
    for cookie in ["", "aba_uilog=off; Path=/", "aba_uilog=maybe; Path=/"] {
        if !cookie.is_empty() {
            let _: bool = s.eval(&format!(
                "(() => {{ document.cookie = {}; return true; }})()",
                js_string(cookie)
            ));
        }
        press(&s, "ob-open");
        wait_out(&s, "opened", "false");
        push(&s, 3);
        tick(&s, 700_000);
        press(&s, "ob-leave");
        press(&s, "ob-send");
        wait_out(&s, "answered", "off");
        assert_eq!(keys(&s), Vec::<String>::new(), "{cookie}");
    }
    assert_eq!(asked(&s), 0);
    assert_eq!(sent(&s), 0);
    // Switched off elsewhere since this address last wrote: what waits goes.
    record(&s);
    open_outbox(&s, 1);
    push(&s, 2);
    assert_eq!(keys(&s).len(), 2);
    let _: bool = s.eval("(() => { document.cookie = 'aba_uilog=off; Path=/'; return true; })()");
    s.reload();
    s.wait_until(
        "document.documentElement.dataset.galleryReady === '1'",
        20_000,
    );
    press(&s, "ob-open");
    wait_out(&s, "opened", "false");
    assert_eq!(keys(&s), Vec::<String>::new());
    s.assert_clean();
}

#[test]
fn asking_switches_on_only_where_the_app_has_one_person() {
    let mut s = Session::new();
    s.open(OUTBOX, EN);
    let ask = |s: &Session| {
        press(s, "ob-ask");
        s.wait_until(
            "document.querySelector(\"[data-out='answered']\").textContent !== ''",
            5000,
        );
        out(s, "answered")
    };
    // Several people, a refusal, no receiver and no connection: no, and nothing is written.
    let nothing = |s: &Session, what: &str| {
        assert_eq!(keys(s), Vec::<String>::new(), "{what}");
        assert!(!cookies(s).contains("aba_uilog"), "{what}: {}", cookies(s));
    };
    assert_eq!(ask(&s), "false", "several");
    nothing(&s, "several");
    for status in ["403", "404", "html"] {
        answer(&s, status);
        assert_eq!(ask(&s), "false", "{status}");
        nothing(&s, status);
    }
    answer(&s, "real");
    s.offline(true);
    assert_eq!(ask(&s), "false", "offline");
    nothing(&s, "offline");
    s.offline(false);
    // One person: the device switches itself on.
    people(&s, "one");
    assert_eq!(ask(&s), "true");
    assert!(cookies(&s).contains("aba_uilog=itself"), "{}", cookies(&s));
    open_outbox(&s, 1);
    // A press was needed here, and the app has one person again: yes, and the key is gone.
    let _: bool =
        s.eval("(() => { localStorage.setItem('aba-uilog.press', '1'); return true; })()");
    press(&s, "ob-open");
    wait_out(&s, "opened", "false");
    assert_eq!(ask(&s), "true");
    assert_eq!(keys(&s), Vec::<String>::new());
    // Switched off: no, and it stays off.
    let _: u16 = s.eval(
        "fetch('/aba/log/off', {method: 'POST', headers: {'Accept': 'application/json', \
         'Content-Type': 'application/x-www-form-urlencoded'}}).then(r => r.status)",
    );
    assert_eq!(ask(&s), "false", "off");
    assert!(cookies(&s).contains("aba_uilog=off"), "{}", cookies(&s));
    assert_eq!(keys(&s), Vec::<String>::new());
}

// ---- the settings section ---------------------------------------------------------------------

/// The section's parts in their order: tag, and the text they show.
fn parts(s: &Session) -> Vec<String> {
    s.eval(&format!(
        "[...document.querySelectorAll({} + ' > *')].map(e => e.tagName.toLowerCase() + ':' + e.textContent)",
        js_string(LOG)
    ))
}

/// The top, height, left and width of every element of the page's settings, rounded to a tenth.
fn boxes(s: &Session) -> Vec<Vec<f64>> {
    s.eval(&format!(
        "[...document.querySelectorAll(\"[data-state='usage-log'] > section:first-of-type, \
         [data-state='usage-log'] > section:first-of-type *, {LOG}, {LOG} > *\")] \
         .map(e => e.getBoundingClientRect()) \
         .map(r => [r.top + scrollY, r.height, r.left, r.width].map(n => Math.round(n * 10) / 10))"
    ))
}

fn button(label: &str) -> String {
    format!(
        "[...document.querySelectorAll('button')].find(b => b.textContent.trim() === {})",
        js_string(label)
    )
}

fn click_label(s: &Session, label: &str) {
    s.wait_until(
        &format!(
            "(b => !!b && !b.hasAttribute('aria-disabled'))({})",
            button(label)
        ),
        5000,
    );
    let _: bool = s.eval(&format!(
        "(() => {{ {}.id = 'pressed-now'; return true; }})()",
        button(label)
    ));
    s.click("#pressed-now");
    let _: bool = s.eval(
        "(() => { document.getElementById('pressed-now')?.removeAttribute('id'); return true; })()",
    );
}

#[test]
fn a_stranger_sees_nothing_and_sends_nothing() {
    let mut s = Session::new();
    s.open(SECTION, EN);
    s.sleep_ms(400);
    assert_eq!(s.count(".settings-section"), 1, "About alone");
    assert_eq!(asked(&s), 0);
    // An app that may ask asks once; an address without a receiver shows nothing.
    for status in ["html", "404", "403"] {
        answer(&s, status);
        s.open(&format!("{SECTION}?asks=1"), EN);
        s.wait_until(
            "performance.getEntriesByType('resource').some(e => e.name.includes('/aba/log/state'))",
            5000,
        );
        s.sleep_ms(400);
        assert_eq!(s.count(".settings-section"), 1, "{status}");
        assert_eq!(asked(&s), 1, "{status}");
    }
    assert_eq!(keys(&s), Vec::<String>::new());
    assert_eq!(sent(&s), 0);
}

#[test]
fn the_switch_starts_and_stops_and_shows_what_is_there() {
    let mut s = Session::new();
    s.open(&format!("{SECTION}?asks=1"), EN);
    // Several people: no mark, the switch is offered.
    s.wait_for(LOG, 5000);
    assert_eq!(s.count(".settings-section"), 2);
    s.assert_ax("region", "Usage log");
    let _: bool =
        s.eval("(() => { localStorage.setItem('aba-uilog.press', '1'); return true; })()");
    click_label(&s, "Start recording");
    s.wait_until("document.cookie.includes('aba_uilog=on')", 5000);
    s.wait_until(&format!("!!{}", button("Stop recording")), 5000);
    assert_eq!(keys(&s), Vec::<String>::new(), "the press key is gone");
    assert_eq!(asked(&s), 2);
    assert!(
        parts(&s)[1].contains("Never what you type"),
        "{:?}",
        parts(&s)
    );
    assert!(
        parts(&s)
            .iter()
            .any(|p| p == "p:On this computer, in every app that runs on it."),
        "{:?}",
        parts(&s)
    );
    // Lines wait: they show, and "Send now" sends them.
    let _: bool = s.eval(
        "(() => { const t = Date.now(); localStorage.setItem('aba-uilog:abc123', \
         [1, 2, 3].map(n => `{\"t\":${t},\"s\":\"abc123\",\"n\":${n},\"e\":\"away\",\"p\":\"/week\",\"ms\":6000}`).join('\\n') + '\\n'); \
         return true; })()",
    );
    s.reload();
    s.wait_until(
        "document.documentElement.dataset.galleryReady === '1'",
        20_000,
    );
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.includes('0 lines today · 3 waiting')",
            js_string(LOG)
        ),
        5000,
    );
    click_label(&s, "Send now");
    stored_when(&s, 3);
    s.wait_until(
        "document.querySelector('[role=status][tabindex]').textContent === 'Sent.'",
        5000,
    );
    s.wait_until(&format!("!{}", button("Send now")), 5000);
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.includes('3 lines today · last at ')",
            js_string(LOG)
        ),
        5000,
    );
    // The button that went had the focus: the status line below it has it now.
    let held: bool =
        s.eval("document.activeElement === document.querySelector('[role=status][tabindex]')");
    assert!(held, "{:?}", s.focused());
    // Stop: the mark says off, and nothing of the log stays on the device.
    let _: bool = s.eval(
        "(() => { localStorage.setItem('aba-uilog:abc123', 'x\\n'); \
         localStorage.setItem('aba-uilog.day', '2000-01-01:1'); return true; })()",
    );
    click_label(&s, "Stop recording");
    s.wait_until("document.cookie.includes('aba_uilog=off')", 5000);
    s.wait_until(&format!("!!{}", button("Start recording")), 5000);
    assert_eq!(keys(&s), Vec::<String>::new());
    let link: (String, String) = s.eval(&format!(
        "(a => [a.getAttribute('href'), a.getAttribute('rel')])(document.querySelector({} + ' a'))",
        js_string(LOG)
    ));
    assert_eq!(link, ("/aba/log".to_string(), "external".to_string()));
    s.assert_clean();
}

#[test]
fn an_address_without_the_switch_says_where_it_is_and_still_sends() {
    let mut s = Session::new();
    s.open(SECTION, EN);
    record(&s);
    let _: bool = s.eval(
        "(() => { localStorage.setItem('aba-uilog:abc123', \
         `{\"t\":${Date.now()},\"s\":\"abc123\",\"n\":1,\"e\":\"away\",\"p\":\"/week\",\"ms\":6000}\\n`); \
         return true; })()",
    );
    answer(&s, "404");
    // Without `asks`: the device records, so the section asks for the state.
    s.reload();
    s.wait_until(
        "document.documentElement.dataset.galleryReady === '1'",
        20_000,
    );
    s.wait_until(
        &format!(
            "document.querySelector({})?.textContent.includes('The switch is in another app')",
            js_string(LOG)
        ),
        5000,
    );
    let text = parts(&s).join("|");
    assert!(text.contains("p:1 waiting"), "{text}");
    assert_eq!(s.count(&format!("{LOG} [aria-disabled]")), 0, "{text}");
    assert!(!text.contains("Stop recording"), "{text}");
    assert_eq!(
        s.count(&format!("{LOG} button")),
        1,
        "Send now alone: {text}"
    );
    assert_eq!(s.count(&format!("{LOG} a")), 0);
    // An address that takes lines but has no switch: they go.
    listen(&s);
    let off = "The server takes nothing now. The lines are kept.";
    for times in 1..=2 {
        click_label(&s, "Send now");
        // A second failure is said again.
        s.wait_until(&format!("window.__said.length === {times}"), 5000);
    }
    assert_eq!(said(&s), [off, off]);
    assert_eq!(waiting(&s), [vec![1]]);
    answer(&s, "real");
    s.offline(true);
    click_label(&s, "Send now");
    s.wait_until("window.__said.length === 3", 5000);
    assert_eq!(said(&s)[2], "No connection. The lines are kept.");
    s.offline(false);
    click_label(&s, "Send now");
    stored_when(&s, 1);
}

/// The status line has two lines and cuts what is longer: what it says now must fit.
fn assert_whole(s: &Session, what: &str) {
    let over: f64 = s.eval(
        "(() => { const e = document.querySelector('[role=status][tabindex]'); \
         return e.scrollHeight - e.clientHeight; })()",
    );
    assert!(over <= 1.0, "{what}: {over} px of the status are cut");
}

/// A font about as wide as the one of the Linux runners.
fn widen(s: &Session) {
    let _: bool = s.eval(
        "(() => { for (const e of document.querySelectorAll('body, body *')) \
         e.style.setProperty('font-family', 'Verdana', 'important'); return true; })()",
    );
}

/// Notes what the status line at the end of the section is given to say.
fn listen(s: &Session) {
    let _: bool = s.eval(
        "(() => { window.__said = []; const line = document.querySelector('[role=status][tabindex]'); \
         new MutationObserver(() => { if (line.textContent) window.__said.push(line.textContent); }) \
         .observe(line, { childList: true, characterData: true, subtree: true }); return true; })()",
    );
}

fn said(s: &Session) -> Vec<String> {
    s.eval("window.__said")
}

/// Holds the answer about the state back, so the first paint can be looked at.
const SLOW_STATE: &str = "const real = window.fetch; window.fetch = (request, init) => \
    String(request.url || request).includes('/aba/log/state') \
    ? new Promise(done => setTimeout(done, 1500)).then(() => real(request, init)) \
    : real(request, init);";

#[test]
fn nothing_moves_when_the_answer_the_lines_and_the_send_come() {
    let mut s = Session::new();
    s.open(SECTION, EN);
    record(&s);
    s.add_init_script(SLOW_STATE);
    let page = format!("{SECTION}?asks=1");
    for view in [
        View::small_phone(),
        View::small_phone().lang("en"),
        EN,
        View::desktop(),
    ] {
        for wide in [false, true] {
            let _: bool = s.eval(
                "(() => { localStorage.setItem('aba-uilog:abc123', \
                 `{\"t\":${Date.now()},\"s\":\"abc123\",\"n\":${Date.now() % 2999 + 1},\"e\":\"away\",\"p\":\"/week\",\"ms\":6000}\\n`); \
                 return true; })()",
            );
            s.open(&page, view);
            if wide {
                widen(&s);
            }
            s.wait_for(LOG, 5000);
            let before = boxes(&s);
            let first = parts(&s);
            let german = view.lang == "de";
            let what = format!("{} {} wide={wide}", view.width, view.lang);
            // The first paint: the switch as the mark says it, the numbers still empty.
            // The paragraph of the numbers, still empty.
            assert_eq!(first[4], "p:", "{what}: {first:?}");
            // "1 Zeile heute" after the first round: the word, not the number's form.
            let today = if german { "heute" } else { "today" };
            s.wait_until(
                &format!(
                    "document.querySelector({}).textContent.includes({})",
                    js_string(LOG),
                    js_string(today)
                ),
                5000,
            );
            assert_eq!(boxes(&s), before, "{what}: the answer");
            s.assert_no_overflow();
            s.screenshot(&format!(
                "uilog-{}{}",
                view.slug(),
                if wide { "-wide" } else { "" }
            ));
            click_label(&s, if german { "Jetzt senden" } else { "Send now" });
            let done = if german { "Gesendet." } else { "Sent." };
            s.wait_until(
                &format!(
                    "document.querySelector('[role=status][tabindex]').textContent === {}",
                    js_string(done)
                ),
                8000,
            );
            // The button has gone; its row and everything above it stand where they stood.
            let after = boxes(&s);
            let button_box = before.iter().filter(|b| !after.contains(b)).count();
            assert!(
                after.iter().all(|b| before.contains(b)),
                "{what}: {before:?}\n{after:?}"
            );
            assert!(button_box <= 1, "{what}: {before:?}\n{after:?}");
        }
    }
    s.assert_clean();
}

/// The address that only takes lines: its state is 404. Nothing may change its height, and nothing
/// of a switch may show on the way.
#[test]
fn nothing_moves_where_there_is_no_switch() {
    let mut s = Session::new();
    s.open(SECTION, EN);
    record(&s);
    answer(&s, "404");
    s.add_init_script(SLOW_STATE);
    for view in [View::small_phone(), View::small_phone().lang("en"), EN] {
        for wide in [false, true] {
            let _: bool = s.eval(
                "(() => { localStorage.setItem('aba-uilog:abc123', \
                 `{\"t\":${Date.now()},\"s\":\"abc123\",\"n\":1,\"e\":\"away\",\"p\":\"/week\",\"ms\":6000}\\n`); \
                 return true; })()",
            );
            s.open(SECTION, view);
            if wide {
                widen(&s);
            }
            s.wait_for(LOG, 5000);
            let german = view.lang == "de";
            let what = format!("{} {} wide={wide}", view.width, view.lang);
            let before = boxes(&s);
            let first = parts(&s);
            assert_eq!(first[2], "p:", "{what}: {first:?}");
            let waits = if german { "1 wartet" } else { "1 waiting" };
            s.wait_until(
                &format!(
                    "document.querySelector({}).textContent.includes({})",
                    js_string(LOG),
                    js_string(waits)
                ),
                5000,
            );
            assert_eq!(boxes(&s), before, "{what}: the answer");
            assert_eq!(s.count(&format!("{LOG} button")), 1, "{what}");
            // A send that the address does not take says so in the room kept for it.
            click_label(&s, if german { "Jetzt senden" } else { "Send now" });
            s.wait_until(
                "document.querySelector('[role=status][tabindex]').textContent !== ''",
                5000,
            );
            assert_eq!(boxes(&s), before, "{what}: after the send");
            assert_whole(&s, &what);
            s.assert_no_overflow();
        }
    }
    for view in [View::small_phone(), View::small_phone().lang("en").dark()] {
        s.open(SECTION, view);
        let _: bool =
            s.eval("(() => { document.documentElement.classList.add('legible'); return true; })()");
        s.wait_for(LOG, 5000);
        s.assert_no_overflow();
        s.screenshot(&format!("uilog-elsewhere-{}", view.slug()));
        s.forced_colors(true);
        s.assert_no_overflow();
        s.screenshot(&format!("uilog-elsewhere-forced-{}", view.slug()));
        s.forced_colors(false);
    }
}

#[test]
fn a_switch_without_a_connection_changes_nothing_and_says_so() {
    let mut s = Session::new();
    s.open(&format!("{SECTION}?asks=1"), EN);
    record(&s);
    let _: bool =
        s.eval("(() => { localStorage.setItem('aba-uilog:abc123', 'x\\n'); return true; })()");
    s.open(&format!("{SECTION}?asks=1"), EN);
    s.wait_until(&format!("!!{}", button("Stop recording")), 5000);
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.includes('lines today')",
            js_string(LOG)
        ),
        5000,
    );
    listen(&s);
    s.offline(true);
    for times in 1..=2 {
        click_label(&s, "Stop recording");
        s.wait_until(&format!("window.__said.length === {times}"), 5000);
    }
    s.offline(false);
    assert_eq!(said(&s), ["Not switched. Nothing has changed."; 2]);
    assert_whole(&s, "not switched");
    assert!(cookies(&s).contains("aba_uilog=on"), "{}", cookies(&s));
    assert_eq!(keys(&s), ["aba-uilog:abc123"]);
    assert!(s.eval::<bool>(&format!("!!{}", button("Stop recording"))));
}

#[test]
fn switched_off_in_another_app_nothing_waits_here_any_more() {
    let mut s = Session::new();
    s.open(&format!("{SECTION}?asks=1"), EN);
    record(&s);
    let _: bool = s.eval(
        "(() => { localStorage.setItem('aba-uilog:abc123', 'x\\n'); \
         localStorage.setItem('aba-uilog.day', '2000-01-01:1'); return true; })()",
    );
    // What "Stop recording" in another app of the device leaves here: the mark `off`.
    let _: u16 = s.eval(
        "fetch('/aba/log/off', {method: 'POST', headers: {'Accept': 'application/json', \
         'Content-Type': 'application/x-www-form-urlencoded'}}).then(r => r.status)",
    );
    s.open(&format!("{SECTION}?asks=1"), EN);
    s.wait_until(&format!("!!{}", button("Start recording")), 5000);
    s.wait_until(
        &format!(
            "document.querySelector({}).textContent.includes('0 waiting')",
            js_string(LOG)
        ),
        5000,
    );
    assert!(!s.eval::<bool>(&format!("!!{}", button("Send now"))));
    assert_eq!(keys(&s), Vec::<String>::new());
}

#[test]
fn the_section_in_every_look() {
    let mut s = Session::new();
    s.open(SECTION, EN);
    record(&s);
    s.check_page(SECTION);
    record(&s);
    for view in [View::small_phone(), View::small_phone().lang("en").dark()] {
        s.open(SECTION, view);
        let _: bool =
            s.eval("(() => { document.documentElement.classList.add('legible'); return true; })()");
        s.wait_for(LOG, 5000);
        s.wait_until(
            &format!(
                "/(Zeilen heute|lines today)/.test(document.querySelector({}).textContent)",
                js_string(LOG)
            ),
            5000,
        );
        s.assert_no_overflow();
        s.screenshot(&format!("uilog-legible-{}", view.slug()));
        s.forced_colors(true);
        s.assert_no_overflow();
        s.screenshot(&format!("uilog-forced-{}", view.slug()));
        s.forced_colors(false);
        s.assert_clean();
    }
    // Every target is large enough to tap.
    let small: Vec<String> = s.eval(&format!(
        "[...document.querySelectorAll({} + ' :is(a, button)')] \
         .filter(e => e.getBoundingClientRect().height < 43.5).map(e => e.textContent)",
        js_string(LOG)
    ));
    assert_eq!(small, Vec::<String>::new());
}

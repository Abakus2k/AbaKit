//! 0.13.0: the usage log on server pages, assets/aba-log.js in a browser: every case of
//! tests/contract/uilog/cases.json through its recorder, a session over several page loads, the mark,
//! the receiver's answers, `theme::log_asks`, and that no text, value or id of a page reaches a line
//! (src/maud_pages/v0130_uilog_maud.rs, the receiver of src/uilog_demo.rs).

use std::collections::BTreeMap;

use aba_browser_tests::maud_pages::v0130_live_parts::drive;
use aba_browser_tests::{Session, View, js_string, repo_root, uilog_demo};
use aba_core::uilog::Line;
use chromiumoxide::cdp::browser_protocol::input::{
    DispatchKeyEventParams, DispatchKeyEventType, DispatchMouseEventParams, DispatchMouseEventType,
};
use chromiumoxide::layout::Point;
use serde_json::Value;

/// Keeps every line the script ever wrote, over page loads, as it wrote it (sent lines leave the
/// waiting place).
const KEEP_LINES: &str = "(() => { const set = Storage.prototype.setItem; \
    Storage.prototype.setItem = function (k, v) { \
      if (k.startsWith('aba-uilog:')) { \
        const all = new Set(JSON.parse(this.getItem('t-raw') || '[]')); \
        v.split('\\n').filter(Boolean).forEach(l => all.add(l)); \
        set.call(this, 't-raw', JSON.stringify([...all])); \
      } \
      return set.call(this, k, v); \
    }; })()";

const PHONE: fn() -> View = || View::phone().lang("en");

fn session() -> Session {
    let s = Session::new();
    s.add_init_script(KEEP_LINES);
    s
}

/// `fetch` from the page: the status and the body.
fn fetch(s: &Session, method: &str, path: &str) -> (u16, String) {
    s.eval::<bool>(&format!(
        "(() => {{ window.answer = undefined; fetch({}, {{ method: '{method}' }})\
         .then(async r => {{ window.answer = [r.status, await r.text()]; }}); return true; }})()",
        js_string(path),
    ));
    s.wait_until("window.answer !== undefined", 10_000);
    s.eval("window.answer")
}

fn switch(s: &mut Session, path: &str, then: &str) {
    s.open_page("/aba/log", PHONE());
    s.click(&format!("form[action='{path}'] button"));
    s.wait_loaded(
        &format!("!!document.querySelector(\"form[action='{then}']\")"),
        10_000,
    );
}

fn switch_on(s: &mut Session) {
    switch(s, "/aba/log/on", "/aba/log/off");
}

/// Every line the script wrote in this tab's life, in the order of session and number.
fn written(s: &Session) -> Vec<Value> {
    let raw: Vec<String> = s.eval("JSON.parse(localStorage.getItem('t-raw') || '[]')");
    let mut lines = BTreeMap::new();
    for text in raw {
        assert!(Line::read(&text).is_ok(), "not a line: {text}");
        let line: Value = serde_json::from_str(&text).expect("json");
        let key = (
            line["s"].as_str().expect("s").to_owned(),
            line["n"].as_u64().expect("n"),
        );
        lines.insert(key, line);
    }
    lines.into_values().collect()
}

/// A line in short: what happened, where, and how it ended.
fn short(line: &Value) -> String {
    ["e", "p", "at", "k", "r", "how", "to"]
        .iter()
        .filter_map(|field| match &line[*field] {
            Value::String(text) => Some(text.clone()),
            Value::Number(number) => Some(number.to_string()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn shorts(s: &Session) -> Vec<String> {
    written(s).iter().map(short).collect()
}

/// Waits until the script has written `count` lines.
fn wait_lines(s: &Session, count: usize) {
    s.wait_until(
        &format!("JSON.parse(localStorage.getItem('t-raw') || '[]').length >= {count}"),
        10_000,
    );
}

fn mark(s: &Session) -> Option<String> {
    s.cookies()
        .into_iter()
        .find(|(name, _)| name == "aba_uilog")
        .map(|(_, value)| value)
}

/// The requests the page made whose address holds `part`.
fn requests(s: &Session, part: &str) -> u32 {
    s.eval(&format!(
        "performance.getEntriesByType('resource').filter(e => e.name.includes({})).length",
        js_string(part)
    ))
}

// ---- the cases -------------------------------------------------------------------------------

/// The runner of tests/uilog_cases.rs, in the page: each case twice, with and without ticking.
const RUN_CASES: &str = r#"(cases) => {
  const T0 = 1766400000000, wrong = [];
  for (const c of cases) {
    if (c.rust) continue;
    for (const ticking of [false, true]) {
      const out = [], rec = window.abaLog.recorder(JSON.parse(JSON.stringify(c.start)), '100000', c.level, T0);
      const ticks = until => { let due; while (ticking && (due = rec.nextTick()) !== null && due <= until) rec.tick(due, out); };
      let last = T0;
      for (const [t, what, f] of c.raw) {
        const now = T0 + t;
        ticks(now);
        if (what === 'add_lost') { rec.tick(now, out); rec.addLost(f.n); } else rec.feed(now, what, f, out);
        last = now;
      }
      if (c.leave !== undefined) {
        ticks(T0 + c.leave);
        rec.leave(T0 + c.leave, out);
        const length = out.length;
        rec.feed(T0 + c.leave + 1, 'mutated', {}, out);
        rec.leave(T0 + c.leave + 2, out);
        if (out.length !== length) wrong.push(c.name + ': a line after the end');
      } else {
        ticks(last + 60000);
        rec.tick(last + 60000, out);
        if (rec.nextTick() !== null) wrong.push(c.name + ': still waits');
      }
      const got = out.map((line, i) => {
        const o = JSON.parse(line);
        if (o.n !== i + 1 || o.s !== '100000') wrong.push(c.name + ': ' + line);
        return line.replace(/^\{"t":\d+,"s":"100000","n":\d+,/, '{');
      });
      if (JSON.stringify(got) !== JSON.stringify(c.lines)) {
        wrong.push(c.name + ' ticking ' + ticking + '\n got ' + got.join('\n     ') + '\n not ' + c.lines.join('\n     '));
        break;
      }
    }
  }
  return wrong;
}"#;

#[test]
fn every_case_passes_through_the_script() {
    let cases = std::fs::read_to_string(repo_root().join("tests/contract/uilog/cases.json"))
        .expect("the cases");
    let cases: Value = serde_json::from_str(&cases).expect("json");
    let cases = &cases["cases"];
    assert!(cases.as_array().is_some_and(|c| c.len() > 40));

    let mut s = Session::new();
    s.open_page("/maud/usage-log", PHONE());
    // Without the route on <html> the script only offers its recorder.
    s.eval::<bool>(
        "(() => { const t = document.createElement('script'); t.src = '/aba/aba-log.js'; \
         document.head.append(t); return true; })()",
    );
    s.wait_until("!!window.abaLog", 10_000);
    let wrong: Vec<String> = s.eval(&format!("({RUN_CASES})({cases})"));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(
        s.eval::<u32>("Object.keys(localStorage).length + Object.keys(sessionStorage).length"),
        0
    );
    s.assert_clean();
}

// ---- a session over page loads ---------------------------------------------------------------

#[test]
fn pages_in_a_row_are_one_session_and_an_id_stays_out() {
    let mut s = session();
    switch_on(&mut s);
    s.open_page("/uilog/start", PHONE());
    wait_lines(&s, 1);
    s.click("#fold summary");
    wait_lines(&s, 2);
    s.click("#inside");
    s.sleep_ms(1700);
    s.click("#fold summary");
    wait_lines(&s, 5);
    s.click("#to-item");
    s.wait_loaded("!!document.querySelector('#to-third')", 10_000);
    s.click("#to-third");
    s.wait_loaded("!!document.querySelector('#back')", 10_000);
    s.eval::<bool>("(() => { history.back(); return true; })()");
    s.wait_loaded("!!document.querySelector('#to-third')", 10_000);
    s.click(".nav-link[href='/uilog/start']");
    s.wait_loaded("!!document.querySelector('#to-item')", 10_000);
    s.sleep_ms(300);

    let lines = written(&s);
    let got: Vec<String> = lines.iter().map(short).collect();
    let wanted = [
        "start cold",
        "press /uilog/start main/card1/fold1 fold open",
        "open /uilog/start main/card1/fold1 fold",
        "press /uilog/start main/fold1/button1 button none",
        "press /uilog/start main/card1/fold1 fold close",
        "close /uilog/start main/card1/fold1 fold action",
        "press /uilog/start main/card1/button2 button go",
        "go /uilog/start link /uilog/item/:",
        "press /uilog/item/: main/button1 button go",
        "go /uilog/item/: link /uilog/third",
        "go /uilog/third back /uilog/item/:",
        "press /uilog/item/: bar/tab1 tab go",
        "go /uilog/item/: tab /uilog/start",
    ];
    assert_eq!(got, wanted, "{lines:#?}");
    let session = lines[0]["s"].as_str().expect("s");
    for (i, line) in lines.iter().enumerate() {
        assert_eq!(line["s"], session, "one session");
        assert_eq!(line["n"], i as u64 + 1, "rising numbers");
        assert!(!line.to_string().contains("kx17"), "an id: {line}");
    }
    assert_eq!(lines[0]["b"], "01234567", "the build");
    assert_eq!(lines[0]["in"], "touch");
    // They reach the receiver: on a page's load what waits is sent.
    assert!(!uilog_demo::stored(&s.url("/")).is_empty());
    s.assert_clean();
}

#[test]
fn a_form_posted_back_to_its_page_is_no_page_change() {
    let mut s = session();
    switch_on(&mut s);
    s.open_page("/uilog/start", PHONE());
    wait_lines(&s, 1);
    // Nothing of the quiet box and the password field.
    s.click("#pad");
    s.click("#pad-field");
    s.type_text("qzpin");
    s.click("#secret");
    s.type_text("hidden");
    s.click("#shown");
    s.type_text("hidden");
    s.click("#name");
    s.type_text("Oats");
    s.click("#tick");
    s.sleep_ms(100);
    s.click("#save");
    s.wait_loaded("!!document.querySelector('.notice.ok')", 10_000);
    s.sleep_ms(1700);

    let lines = written(&s);
    let got: Vec<String> = lines.iter().map(short).collect();
    let wanted = [
        "start cold",
        "press /uilog/start main/form1/text1 text none",
        "edit /uilog/start main/form1/text1 text",
        "press /uilog/start main/form1/check1 check change",
        "change /uilog/start main/form1/check1 check 2",
        "press /uilog/start main/form1/button1 button go",
        "note /uilog/start main info",
    ];
    assert_eq!(got, wanted, "{lines:#?}");
    assert_eq!(lines[5]["u"], "save");
    assert_eq!(lines[5]["v"], "primary");
    for line in &lines {
        let text = line.to_string();
        assert!(!text.contains("Oats") && !text.contains("qzpin"), "{text}");
    }
    s.assert_clean();
}

#[test]
fn without_the_mark_there_is_no_tag_no_request_and_nothing_kept() {
    let mut s = session();
    for cookie in ["none", "off"] {
        if cookie == "off" {
            switch_on(&mut s);
            switch(&mut s, "/aba/log/off", "/aba/log/on");
            assert_eq!(mark(&s).as_deref(), Some("off"));
        }
        for path in ["/uilog/start", "/uilog/item/3"] {
            s.open_page(path, PHONE());
            s.click("#words");
            s.sleep_ms(200);
            assert!(!s.exists("script[src='/aba/aba-log.js']"), "{cookie}");
            assert!(!s.exists("html[data-route]"), "{cookie}");
            assert_eq!(requests(&s, "/aba/log"), 0, "{cookie}");
            assert_eq!(
                s.eval::<u32>(
                    "[...Object.keys(localStorage), ...Object.keys(sessionStorage)]\
                     .filter(k => k !== 't-raw').length"
                ),
                0,
                "{cookie}"
            );
            s.assert_clean();
        }
    }
    assert_eq!(uilog_demo::sends(&s.url("/")), 0);
}

// ---- the receiver's answers ------------------------------------------------------------------

fn waiting(s: &Session) -> u32 {
    s.eval(
        "Object.keys(localStorage).filter(k => k.startsWith('aba-uilog:'))\
         .reduce((n, k) => n + localStorage.getItem(k).split('\\n').filter(Boolean).length, 0)",
    )
}

/// A press that is written at once: on words, which do nothing.
fn miss(s: &Session) {
    s.click("#words");
    s.sleep_ms(200);
}

fn answer(s: &Session, status: &str) {
    let path = format!("/__harness/uilog/answer?status={status}");
    assert_eq!(fetch(s, "POST", &path).0, 204);
}

/// Counts in `window.__heard` the sends whose answer the page has, for an answer that leaves nothing
/// else to see. The count moves a task after the answer came, so the script has dealt with it.
const HEARD: &str = r#"
(() => {
  const real = window.fetch.bind(window);
  window.__heard = 0;
  window.fetch = (path, init) => real(path, init).then(answer => {
    if (path === '/aba/log') setTimeout(() => window.__heard++);
    return answer;
  });
})();
"#;

/// Leaves the tab as a new one would be: nothing waits, a new session. (The page it does this on
/// has no log script.)
fn fresh(s: &mut Session) {
    s.open_page("/__harness/covered", PHONE());
    s.eval::<bool>("(() => { localStorage.clear(); sessionStorage.clear(); return true; })()");
}

#[test]
fn offline_and_the_receivers_other_answers_are_kept_to() {
    let mut s = session();
    switch_on(&mut s);

    // Without a network the lines wait, and go when it is back.
    s.open_page("/uilog/start", PHONE());
    s.wait_until(
        "!Object.keys(localStorage).some(k => k.startsWith('aba-uilog:'))",
        10_000,
    );
    wait_lines(&s, 1);
    s.offline(true);
    miss(&s);
    assert_eq!(waiting(&s), 1);
    s.offline(false);
    s.wait_until(
        "!Object.keys(localStorage).some(k => k.startsWith('aba-uilog:'))",
        40_000,
    );
    assert_eq!(uilog_demo::stored(&s.url("/")).len(), 2);

    // Too many for today: they wait, and nothing more is written or sent.
    fresh(&mut s);
    answer(&s, "429");
    s.open_page("/uilog/start", PHONE());
    s.wait_until(
        "(localStorage.getItem('aba-uilog.day') || '').endsWith(':10001')",
        10_000,
    );
    let (sends, kept) = (uilog_demo::sends(&s.url("/")), waiting(&s));
    miss(&s);
    s.reload();
    miss(&s);
    assert_eq!(uilog_demo::sends(&s.url("/")), sends);
    assert_eq!(waiting(&s), kept);

    // A web page in the receiver's place: this page sends no more, the lines stay.
    answer(&s, "real");
    fresh(&mut s);
    answer(&s, "html");
    let sends = uilog_demo::sends(&s.url("/"));
    // The page is told late, so that a press before it knows would show every time.
    assert_eq!(fetch(&s, "POST", "/__harness/uilog/hold?ms=500").0, 204);
    s.add_init_script(HEARD);
    s.open_page("/uilog/start", PHONE());
    s.wait_until("window.__heard === 1", 10_000);
    assert_eq!(uilog_demo::sends(&s.url("/")), sends + 1);
    miss(&s);
    assert_eq!(uilog_demo::sends(&s.url("/")), sends + 1);
    assert_eq!(waiting(&s), 1, "the start line stays, nothing is added");

    // 409: the device has to press the switch again; what waits is forgotten.
    answer(&s, "real");
    fresh(&mut s);
    answer(&s, "409");
    s.open_page("/uilog/start", PHONE());
    s.wait_until("localStorage.getItem('aba-uilog.press') === '1'", 10_000);
    miss(&s);
    assert_eq!(waiting(&s), 0);
    assert_eq!(
        s.eval::<Option<String>>("localStorage.getItem('aba-uilog.day')"),
        None
    );
}

// ---- log_asks --------------------------------------------------------------------------------

#[test]
fn behind_log_asks_a_device_asks_once_a_tab_and_starts_when_it_may() {
    // Several people: the device may not start by itself.
    let mut s = session();
    s.open_page("/uilog/ask/start", PHONE());
    assert!(s.exists("script[src='/aba/aba-log.js'][data-asks]"));
    s.wait_until(
        "performance.getEntriesByType('resource').some(e => e.name.includes('/aba/log/state'))",
        10_000,
    );
    s.sleep_ms(300);
    assert_eq!(requests(&s, "/aba/log"), 1, "one question, nothing else");
    assert_eq!(mark(&s), None);
    s.open_page("/uilog/ask/item/4", PHONE());
    miss(&s);
    assert_eq!(requests(&s, "/aba/log/state"), 0, "once a tab");
    assert_eq!(waiting(&s), 0);
    assert_eq!(shorts(&s), Vec::<String>::new());
    s.assert_clean();

    // One person: it asks, switches itself on and records.
    let mut s = session();
    s.open_page("/maud/usage-log", PHONE());
    assert_eq!(fetch(&s, "POST", "/__harness/uilog/people?n=one").0, 204);
    s.open_page("/uilog/ask/start", PHONE());
    wait_lines(&s, 1);
    assert_eq!(mark(&s).as_deref(), Some("itself"));
    assert_eq!(requests(&s, "/aba/log/state"), 1);
    assert_eq!(requests(&s, "/aba/log/on"), 1);
    miss(&s);
    s.open_page("/uilog/ask/item/4", PHONE());
    miss(&s);
    assert_eq!(requests(&s, "/aba/log/state"), 0);
    let got = shorts(&s);
    let wanted = [
        "start cold",
        "miss /uilog/ask/start main/card1/text",
        "go /uilog/ask/start code /uilog/ask/item/:",
        "miss /uilog/ask/item/: main/text",
    ];
    assert_eq!(got, wanted);
    s.assert_clean();

    // "Off" holds: no script, whatever the app.
    switch(&mut s, "/aba/log/off", "/aba/log/on");
    s.open_page("/uilog/ask/start", PHONE());
    assert!(!s.exists("script[src='/aba/aba-log.js']"));
    assert_eq!(mark(&s).as_deref(), Some("off"));
}

// ---- no text, value or id reaches a line -----------------------------------------------------

/// A word that is nowhere else, put into every text, value, name, id and address of a page.
const MARKER: &str = "qxjvwk";

const INJECT: &str = r#"(() => {
  const M = 'qxjvwk';
  const names = ['placeholder', 'id', 'name', 'title', 'alt', 'aria-label', 'aria-labelledby', 'aria-describedby',
    'aria-description', 'aria-valuetext', 'data-entry', 'value'];
  function mark() {
    const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    let node;
    while ((node = walk.nextNode())) if (node.data.trim() && !node.data.includes(M)) node.data += ' ' + M;
    for (const el of document.body.querySelectorAll('*')) {
      for (const name of names) {
        const value = el.getAttribute(name);
        if (value !== null && !value.includes(M)) el.setAttribute(name, value + ' ' + M);
      }
      if (el.matches('button, a, summary, input, select') && !el.hasAttribute('data-ui')) el.setAttribute('data-ui', M);
      const href = el.tagName === 'A' && el.getAttribute('href');
      if (href && !href.includes(M) && href[0] !== '#') el.setAttribute('href', href + '?' + M);
    }
  }
  document.addEventListener('DOMContentLoaded', () => {
    mark();
    new MutationObserver(mark).observe(document.body, { childList: true, subtree: true, characterData: true });
  });
  addEventListener('click', e => { if (e.target.closest && e.target.closest('a[href]')) e.preventDefault(); }, true);
  addEventListener('submit', e => e.preventDefault(), true);
})()"#;

/// The maud gallery's pages and the ones with ids in their address.
fn pages(s: &mut Session) -> Vec<String> {
    s.open_page("/maud", PHONE());
    let mut pages: Vec<String> = s.eval(
        "[...new Set([...document.querySelectorAll('main a[href^=\"/maud/\"]')]\
         .map(a => a.getAttribute('href').split('?')[0]))]",
    );
    assert!(pages.len() > 30, "{pages:?}");
    pages.extend(["/uilog/start", "/uilog/item/qxjvwk123", "/uilog/third"].map(str::to_owned));
    pages
}

fn wheel(s: &Session, x: f64, y: f64, dy: f64) {
    let event = DispatchMouseEventParams::builder()
        .r#type(DispatchMouseEventType::MouseWheel)
        .x(x)
        .y(y)
        .delta_x(0.0)
        .delta_y(dy)
        .build()
        .expect("a wheel");
    s.block_on(s.page().execute(event)).expect("the wheel");
}

/// The value of `js`, or `None` while the page is going elsewhere (a script of a page that reloads
/// itself or sends a form without a `submit` event).
fn try_eval<T: serde::de::DeserializeOwned>(s: &Session, js: &str) -> Option<T> {
    s.block_on(s.page().evaluate(js)).ok()?.into_value().ok()
}

/// Presses what a page has, types in its fields and scrolls it.
fn use_page(s: &Session) {
    let number = "(() => { const all = [...document.querySelectorAll('a, button, input, select, textarea, \
                  summary, label, [role], [tabindex], p, h2, .row')]; all.forEach((e, i) => e.dataset.slip = i); \
                  return Math.min(all.length, 70); })()";
    // A page can still be on its way to itself (one that reloads): asked again when it is there.
    let count: usize = (0..20)
        .find_map(|_| {
            try_eval(s, number).or_else(|| {
                s.sleep_ms(250);
                None
            })
        })
        .unwrap_or_else(|| s.eval(number));
    for i in 0..count {
        let middle: Option<Option<(f64, f64)>> = try_eval(
            s,
            &format!(
                "(() => {{ const e = document.querySelector('[data-slip=\"{i}\"]'); if (!e) return null; \
                 e.scrollIntoView({{ block: 'center', inline: 'center' }}); const r = e.getBoundingClientRect(); \
                 return r.width && r.height ? [r.left + r.width / 2, r.top + r.height / 2] : null; }})()"
            ),
        );
        let Some(Some((x, y))) = middle else { continue };
        if s.block_on(s.page().click(Point { x, y })).is_err() {
            continue;
        }
        let field: Option<bool> = try_eval(
            s,
            "(() => { const e = document.activeElement; return !!e && \
             e.matches('input:not([type=checkbox]):not([type=radio]):not([type=file]), textarea'); })()",
        );
        if field == Some(true) {
            s.type_text(MARKER);
        }
    }
    s.wait_loaded("!!document.body", 10_000);
    s.press("Escape");
    s.press("Tab");
    for _ in 0..3 {
        wheel(s, 200.0, 400.0, 500.0);
        s.sleep_ms(120);
    }
    s.eval::<bool>(
        "(() => { document.querySelectorAll('*').forEach(e => { if (e.scrollWidth > e.clientWidth + 8) \
         e.scrollLeft = 200; }); return true; })()",
    );
    // What waits for a rest (a run of keys, a scroll, a press) is written.
    s.sleep_ms(2100);
}

#[test]
fn no_text_value_or_id_of_a_page_reaches_a_line() {
    let mut s = session();
    switch_on(&mut s);
    let pages = pages(&mut s);
    s.add_init_script(INJECT);
    for page in &pages {
        // A new session per page, so that no page meets a spent budget.
        s.eval::<bool>("(() => { sessionStorage.clear(); return true; })()");
        s.open_page(page, PHONE());
        use_page(&s);
    }
    let lines = written(&s);
    assert!(lines.len() > pages.len() * 3, "{} lines", lines.len());
    let kinds: std::collections::BTreeSet<&str> =
        lines.iter().filter_map(|l| l["e"].as_str()).collect();
    for kind in ["start", "press", "miss", "change", "edit", "scroll", "open"] {
        assert!(kinds.contains(kind), "{kind}: {kinds:?}");
    }
    let mut kept: Vec<String> = lines.iter().map(Value::to_string).collect();
    kept.extend(uilog_demo::stored(&s.url("/")));
    kept.push(s.eval(
        "Object.keys(localStorage).filter(k => k.startsWith('aba-uilog')).map(k => k + localStorage.getItem(k)).join()",
    ));
    kept.push(s.eval("sessionStorage.getItem('aba-uilog.tab') || ''"));
    for text in kept {
        for start in 0..MARKER.len() - 3 {
            let part = &MARKER[start..start + 4];
            assert!(!text.contains(part), "{part} in {text}");
        }
    }
}

#[test]
fn every_maud_page_records_under_the_strict_policy() {
    let mut s = session();
    let strict = aba_browser_tests::server::router(aba_browser_tests::gallery_dist()).layer(
        axum::middleware::from_fn(aba_kit::http::security_headers_strict),
    );
    let address = s.block_on(async {
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .expect("a port");
        let address = listener.local_addr().expect("an address");
        tokio::spawn(async move {
            let _ = axum::serve(listener, strict).await;
        });
        address
    });
    let pages = pages(&mut s);
    s.open_url(&format!("http://{address}/aba/log"), PHONE());
    s.click("form[action='/aba/log/on'] button");
    s.wait_loaded(
        "!!document.querySelector(\"form[action='/aba/log/off']\")",
        10_000,
    );
    for page in &pages {
        // A new session per page: its start line says that the page does record.
        s.eval::<bool>("(() => { sessionStorage.clear(); return true; })()");
        s.open_url(&format!("http://{address}{page}?lang=en"), PHONE());
        s.wait_until(
            "!!window.abaLog && \
             (JSON.parse(sessionStorage.getItem('aba-uilog.tab') || 'null')?.s.n || 0) >= 1",
            10_000,
        );
        s.sleep_ms(50);
        s.assert_clean();
    }
}

// ---- what a field, a live part and a page of its own movement leave out --------------------------

fn events_of(s: &Session, event: &str) -> usize {
    written(s).iter().filter(|line| line["e"] == event).count()
}

/// A key as a real keyboard sends it, `repeat` for one that is held.
fn key(s: &Session, kind: DispatchKeyEventType, name: &str, code: i64, repeat: bool) {
    let event = DispatchKeyEventParams::builder()
        .r#type(kind)
        .key(name)
        .code(name)
        .windows_virtual_key_code(code)
        .auto_repeat(repeat)
        .build()
        .expect("a key");
    s.block_on(s.page().execute(event)).expect("the key");
}

#[test]
fn a_text_area_that_follows_the_caret_gives_no_scroll() {
    let mut s = session();
    switch_on(&mut s);
    s.open_page("/uilog/write", PHONE());
    wait_lines(&s, 1);
    s.click("#long");
    for _ in 0..8 {
        s.type_text("qzword");
        s.press("Enter");
    }
    assert!(
        s.eval::<bool>("document.querySelector('#long').scrollTop > 0"),
        "the area followed the caret"
    );
    s.sleep_ms(1_600);
    assert_eq!(events_of(&s, "press"), 1);
    assert_eq!(events_of(&s, "scroll"), 0, "{:#?}", written(&s));
    s.assert_clean();
}

#[test]
fn a_held_key_counts_once_and_enter_and_space_are_no_shortcut() {
    let mut s = session();
    switch_on(&mut s);
    s.open_page("/uilog/write", PHONE());
    wait_lines(&s, 1);
    // A page that takes Enter and Space itself.
    s.eval::<bool>(
        "(() => { addEventListener('keydown', e => { if (e.key === 'Enter' || e.key === ' ') \
         e.preventDefault(); }, true); return true; })()",
    );
    s.press("Enter");
    s.press(" ");
    key(&s, DispatchKeyEventType::RawKeyDown, "ArrowDown", 40, false);
    for _ in 0..3 {
        key(&s, DispatchKeyEventType::RawKeyDown, "ArrowDown", 40, true);
    }
    key(&s, DispatchKeyEventType::KeyUp, "ArrowDown", 40, false);
    s.sleep_ms(2_400);
    let lines = written(&s);
    let keys: Vec<&Value> = lines.iter().filter(|line| line["e"] == "keys").collect();
    assert_eq!(keys.len(), 1, "{lines:#?}");
    assert_eq!(keys[0]["arrow"], 1, "{}", keys[0]);
    assert_eq!(keys[0]["cut"].as_u64().unwrap_or(0), 0, "{}", keys[0]);
    s.assert_clean();
}

#[test]
fn an_open_fold_in_a_part_that_is_replaced_gives_no_line() {
    const ID: &str = "uilog-fold";
    drive(ID, |d| d.every = 5);
    let mut s = session();
    switch_on(&mut s);
    s.open_page(&format!("/maud/live-driven/{ID}"), PHONE());
    wait_lines(&s, 1);
    s.click("#inner-fold > summary");
    wait_lines(&s, 3);
    assert_eq!(events_of(&s, "open"), 1);
    // The part waits while the focus is in it.
    s.eval::<bool>("(() => { document.activeElement.blur(); return true; })()");
    drive(ID, |d| d.value = 2);
    s.wait_until(
        "document.querySelector('#value').textContent === 'Value 2'",
        20_000,
    );
    assert!(s.eval::<bool>("document.querySelector('#inner-fold').open"));
    s.sleep_ms(500);
    assert_eq!(events_of(&s, "open"), 1, "{:#?}", written(&s));
    s.assert_clean();
}

#[test]
fn a_page_that_changes_by_itself_is_no_use_of_the_tab() {
    let mut s = session();
    switch_on(&mut s);
    s.open_page("/uilog/start", PHONE());
    wait_lines(&s, 1);
    s.sleep_ms(300);
    let seen = "JSON.parse(sessionStorage.getItem('aba-uilog.tab')).seen";
    let before: u64 = s.eval(seen);
    s.eval::<bool>(
        "(() => { let n = 0; const tick = setInterval(() => { \
         document.querySelector('#words').textContent = 'Now ' + ++n; \
         if (n === 5) clearInterval(tick); }, 100); return true; })()",
    );
    s.wait_until(
        "document.querySelector('#words').textContent === 'Now 5'",
        5_000,
    );
    s.sleep_ms(200);
    assert_eq!(s.eval::<u64>(seen), before, "a change kept the tab awake");
    s.assert_clean();
}

#[test]
fn switched_off_elsewhere_the_open_page_drops_what_waits() {
    let mut s = session();
    switch_on(&mut s);
    s.open_page("/uilog/start", PHONE());
    wait_lines(&s, 1);
    s.wait_until(
        "!Object.keys(localStorage).some(k => k.startsWith('aba-uilog:'))",
        10_000,
    );
    s.offline(true);
    miss(&s);
    assert_eq!(waiting(&s), 1);
    // "Stop recording" in another tab: its answer sets this cookie.
    s.eval::<bool>("(() => { document.cookie = 'aba_uilog=off; Path=/'; return true; })()");
    s.offline(false);
    miss(&s);
    assert_eq!(waiting(&s), 0);
    let tab = "sessionStorage.getItem('aba-uilog.tab')";
    let kept: String = s.eval(tab);
    miss(&s);
    assert_eq!(s.eval::<String>(tab), kept, "the capture ended");
}

#[test]
fn a_refusal_that_a_question_does_not_lift_ends_the_capture() {
    let mut s = session();
    switch_on(&mut s);
    answer(&s, "403");
    s.open_page("/uilog/ask/start", PHONE());
    s.wait_until(
        "performance.getEntriesByType('resource').some(e => e.name.includes('/aba/log/state'))",
        10_000,
    );
    s.sleep_ms(500);
    assert_eq!(waiting(&s), 1, "the start line stays");
    miss(&s);
    assert_eq!(waiting(&s), 1, "nothing is added");
    answer(&s, "real");
}

#[test]
fn an_idle_page_tries_again_after_a_server_in_trouble() {
    let mut s = session();
    switch_on(&mut s);
    answer(&s, "500");
    s.open_page("/uilog/start", PHONE());
    wait_lines(&s, 1);
    s.sleep_ms(500);
    assert_eq!(waiting(&s), 1);
    answer(&s, "real");
    // Nothing is touched and the network does not change: only the timer can do it.
    s.wait_until(
        "!Object.keys(localStorage).some(k => k.startsWith('aba-uilog:'))",
        45_000,
    );
    assert_eq!(uilog_demo::stored(&s.url("/")).len(), 1);
}

// ---- both captures, one address ------------------------------------------------------------------

#[test]
fn a_browser_app_and_a_server_page_write_into_one_log() {
    let mut s = session();
    switch_on(&mut s);
    s.open_page("/?demo=uilog", PHONE());
    s.wait_until("document.documentElement.dataset.demoReady === '1'", 20_000);
    s.sleep_ms(1_100);
    s.click("#count");
    s.sleep_ms(2_000);
    s.open_page("/uilog/start", PHONE());
    wait_lines(&s, 1);
    s.click("#fold summary");
    s.sleep_ms(2_000);
    s.open_page("/__harness/covered", PHONE());
    let mut lines = Vec::new();
    for _ in 0..50 {
        lines = uilog_demo::stored(&s.url("/"));
        if lines
            .iter()
            .filter(|l| l.contains("\"e\":\"press\""))
            .count()
            >= 2
        {
            break;
        }
        s.sleep_ms(200);
    }
    let lines: Vec<Value> = lines
        .iter()
        .map(|line| serde_json::from_str(line).expect("json"))
        .collect();
    let of = |event: &str| -> Vec<&Value> { lines.iter().filter(|l| l["e"] == event).collect() };
    let (starts, presses) = (of("start"), of("press"));
    assert_eq!((starts.len(), presses.len()), (2, 2), "{lines:#?}");
    assert_ne!(starts[0]["s"], starts[1]["s"], "two sessions");
    assert_eq!(starts[0]["d"], starts[1]["d"], "one device");
    for start in &starts {
        assert_eq!(
            presses.iter().filter(|p| p["s"] == start["s"]).count(),
            1,
            "{lines:#?}"
        );
    }
}

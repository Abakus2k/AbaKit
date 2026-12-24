//! 0.13.0: the capture of the usage log in a browser app, in headless Chrome against the receiver of
//! the test server. The app is the gallery's demo (`/?demo=uilog`), the slip test walks every page of
//! the gallery. Every press is real input (mouse, touch or key through the DevTools protocol): the
//! log hears no event that a script made.

use std::io::{Read, Write};
use std::net::TcpStream;

use aba_browser_tests::uilog_demo::stored;
use aba_browser_tests::{Session, View, js_string};
use aba_core::uilog::Line;
use chromiumoxide::cdp::browser_protocol::input::{
    DispatchMouseEventParams, DispatchMouseEventType,
};
use chromiumoxide::cdp::js_protocol::heap_profiler::CollectGarbageParams;
use serde_json::Value;

const EN: View = View::phone().lang("en");
const WIDE: View = View::desktop().lang("en");
const APP: &str = "/?demo=uilog";
/// A page of the gallery that is no app of its own and starts nothing.
const PLAIN: &str = "/flows/usage-log-outbox";

// ---- the receiver -----------------------------------------------------------------------------

/// A `POST` to the test server that does not go through the page.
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

fn answer(s: &Session, status: &str) {
    post(s, &format!("/__harness/uilog/answer?status={status}"));
}

fn people(s: &Session, n: &str) {
    post(s, &format!("/__harness/uilog/people?n={n}"));
}

/// "Start recording" (`on`) or "Stop recording" (`off`), as the settings section sends it.
fn switch(s: &Session, to: &str) {
    let status: u16 = s.eval(&format!(
        "fetch('/aba/log/{to}', {{method: 'POST', headers: {{'Accept': 'application/json', \
         'Content-Type': 'application/x-www-form-urlencoded'}}}}).then(r => r.status)"
    ));
    assert_eq!(status, 200);
}

fn cookies(s: &Session) -> String {
    s.eval("document.cookie")
}

/// Every key of the log in `localStorage`.
fn keys(s: &Session) -> Vec<String> {
    s.eval("Object.keys(localStorage).filter(k => k.startsWith('aba-uilog'))")
}

/// The requests of this page to the receiver.
fn asked(s: &Session) -> Vec<String> {
    s.eval(
        "performance.getEntriesByType('resource').map(e => new URL(e.name).pathname) \
         .filter(p => p.startsWith('/aba/log'))",
    )
}

// ---- the app ----------------------------------------------------------------------------------

fn ready(s: &Session) {
    s.wait_until("document.documentElement.dataset.demoReady === '1'", 20_000);
}

fn open_app(s: &mut Session, path: &str, view: View) {
    s.open_page(path, view);
    ready(s);
    // The recorder begins with the first frame; without keys it looks a second back.
    s.sleep_ms(1_100);
}

/// The demo app at `path` on a device that records.
fn recording(path: &str, view: View) -> Session {
    let mut s = Session::new();
    s.open(PLAIN, view);
    switch(&s, "on");
    open_app(&mut s, path, view);
    s
}

/// Every line of the log so far: those the receiver has and those that wait here.
fn lines(s: &Session) -> Vec<Value> {
    let waiting: Vec<String> = s.eval(
        "Object.keys(localStorage).filter(k => k.startsWith('aba-uilog:')) \
         .flatMap(k => localStorage.getItem(k).split('\\n').filter(Boolean))",
    );
    let mut all: Vec<Value> = stored(&s.url(""))
        .into_iter()
        .chain(waiting)
        .map(|line| {
            // A receiver writes its sign for the device into a start line.
            let own = line.replacen("\"d\":\"0000\",", "", 1);
            Line::read(&own).unwrap_or_else(|why| panic!("{why:?}: {line}"));
            serde_json::from_str(&line).expect("JSON")
        })
        .collect();
    all.sort_by_key(|line| (line["t"].as_u64(), line["n"].as_u64()));
    all.dedup_by_key(|line| (line["s"].clone(), line["n"].clone()));
    all
}

/// What `act` brings: the lines that are new when everything has rested.
fn after(s: &Session, act: impl FnOnce()) -> Vec<Value> {
    let before = lines(s).len();
    act();
    s.sleep_ms(2_300);
    lines(s).split_off(before)
}

/// The events' names of `lines`.
fn events(lines: &[Value]) -> Vec<&str> {
    lines.iter().map(|line| word(line, "e")).collect()
}

fn word<'a>(line: &'a Value, field: &str) -> &'a str {
    line[field].as_str().unwrap_or("")
}

#[track_caller]
fn only<'a>(lines: &'a [Value], event: &str) -> &'a Value {
    let mut found = lines.iter().filter(|line| word(line, "e") == event);
    let one = found
        .next()
        .unwrap_or_else(|| panic!("no {event} in {lines:#?}"));
    assert!(found.next().is_none(), "one {event} in {lines:#?}");
    one
}

/// Taps the middle of `selector` with a finger.
fn tap(s: &Session, selector: &str) {
    let _: bool = s.eval(&format!(
        "(() => {{ const e = document.querySelector({}); const b = e.getBoundingClientRect(); \
         if (b.top < 60 || b.bottom > innerHeight - 90) e.scrollIntoView({{block: 'center'}}); \
         return true; }})()",
        js_string(selector)
    ));
    let at = s.middle(selector);
    tap_at(s, at);
}

fn tap_at(s: &Session, at: (f64, f64)) {
    s.touch(0, &[at]);
    s.sleep_ms(40);
    s.touch(1, &[]);
}

/// Drags a finger from `from` by `dy` in steps.
fn drag(s: &Session, from: (f64, f64), (dx, dy): (f64, f64)) {
    s.touch(0, &[from]);
    for step in 1..=10 {
        let part = f64::from(step) / 10.0;
        s.touch(1, &[(from.0 + dx * part, from.1 + dy * part)]);
        s.sleep_ms(12);
    }
    s.touch(1, &[]);
}

fn wheel(s: &Session, at: (f64, f64), dy: f64) {
    let event = DispatchMouseEventParams::builder()
        .r#type(DispatchMouseEventType::MouseWheel)
        .x(at.0)
        .y(at.1)
        .delta_x(0.0)
        .delta_y(dy)
        .build()
        .expect("a wheel event");
    s.block_on(s.page().execute(event)).expect("the wheel");
}

fn number(s: &Session, script: &str) -> f64 {
    s.eval(script)
}

// ---- no text of a page reaches the log ----------------------------------------------------------

/// The word that is written into every text of a page: small letters, so that it could pass for a
/// name or a route.
const MARKER: &str = "qxjwvkzb";

/// Writes the marker into every text node, value and attribute that can hold a text, now and after
/// every change, once the page is ready. `data-ui` holds a name without its check.
const PLANT: &str = r#"
(() => {
  const M = "qxjwvkzb";
  const NAMES = ["id", "name", "href", "title", "alt", "placeholder", "data-ui", "value", "class"];
  const one = (e) => {
    if (e.nodeType === 3) {
      if (e.data.trim() && !e.data.includes(M) && e.parentNode && !/^(SCRIPT|STYLE)$/.test(e.parentNode.nodeName)) e.data = M + e.data;
      return;
    }
    if (e.nodeType !== 1 || e.closest("head")) return;
    for (const a of [...e.attributes]) {
      if (a.value.includes(M)) continue;
      if (a.name === "class") { e.classList.add(M); continue; }
      if (NAMES.includes(a.name) || a.name.startsWith("aria-label") || a.name === "aria-valuetext") {
        if (a.name === "data-ui") e.setAttribute(a.name, M);
        else if (a.name === "value" && !/^(text|search|)$/.test(e.type || "")) continue;
        else if (a.name === "href" && e.nodeName !== "A") continue;
        else e.setAttribute(a.name, a.value + M);
      }
    }
    if (/^(BUTTON|A)$/.test(e.nodeName) && !e.hasAttribute("data-ui")) e.setAttribute("data-ui", M);
    if (e.matches("textarea, input[type=text], input[type=search]") && !e.value.includes(M)) e.value = M + e.value;
  };
  const all = (n) => { one(n); if (n.childNodes) n.childNodes.forEach(all); };
  window.__plant = () => {
    all(document.body);
    new MutationObserver((list) => {
      for (const r of list) { if (r.type === "childList") r.addedNodes.forEach(all); else one(r.target); }
    }).observe(document.body, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: NAMES });
    return document.body.textContent.includes(M);
  };
  // A press on a link stays on the page.
  addEventListener("click", (e) => { if (e.target.closest && e.target.closest("a")) e.preventDefault(); }, true);
})();
"#;

/// Where the next control that was not pressed yet can be pressed (`null` when there is none),
/// whether the last press went into a field, and whether what is open has to be left. While a
/// sheet or a menu is open its own controls come first, so that what is in it is pressed too.
const NEXT_CONTROL: &str = r#"(() => {
  const typed = document.activeElement?.matches("input, textarea") ?? false;
  const layer = [...document.querySelectorAll(
    "dialog[open], .menu-list:not([hidden]), .nav-more-menu[open] .nav-more-list")]
    .filter(l => !l.__left && l.checkVisibility()).at(-1);
  const all = (layer || document).querySelectorAll(
    "button, a, summary, select, input, textarea, label, [role=button], [role^=menuitem]");
  const place = (e) => {
    const way = [e.className, e.type];
    for (let n = e; n && n !== document.body; n = n.parentElement) {
      way.push(n.tagName + [...n.parentElement.children].indexOf(n));
    }
    return way.join("/");
  };
  window.__pressed = window.__pressed || new Set();
  for (const e of all) {
    if (!e.checkVisibility() || window.__pressed.has(place(e))) continue;
    window.__pressed.add(place(e));
    e.scrollIntoView({ block: "center" });
    const b = e.getBoundingClientRect();
    const x = b.left + b.width / 2, y = b.top + b.height / 2;
    if (b.width < 1 || x < 0 || y < 0 || x >= innerWidth || y >= innerHeight) continue;
    if (layer) window.__inside = (window.__inside || 0) + 1;
    return [[x, y], typed, false];
  }
  if (layer) {
    // Everything in it was pressed. One that Escape does not close is left alone from now on.
    layer.__left = true;
    return [null, typed, true];
  }
  return [null, typed, false];
})()"#;

/// Everything on the page that scrolls is scrolled down.
const SCROLL_ALL: &str = r#"(() => {
  for (const e of [document.scrollingElement, ...document.querySelectorAll("body *")]) {
    if (e.scrollHeight > e.clientHeight + 4) { e.scrollTop = 0; e.scrollTop = e.scrollHeight; }
  }
  return true;
})()"#;

fn holds_marker(text: &str) -> bool {
    let text = text.to_lowercase();
    (0..=MARKER.len() - 4).any(|at| text.contains(&MARKER[at..at + 4]))
}

/// Presses, types and scrolls on every gallery page whose number leaves `part` when divided by
/// `of`, in `view`. A page with more than `PRESSES` controls fails the test.
fn slip(part: usize, of: usize, view: View) {
    const PRESSES: usize = 160;
    /// Page loads per session: Chrome keeps 50.
    const LOADS: usize = 36;
    let mut s = Session::new();
    s.open("/", WIDE);
    let mut pages: Vec<String> = s.eval(
        "[...document.querySelectorAll('main a[href]')].map(a => a.getAttribute('href')) \
         .filter(h => /^\\/[a-z-]+\\/[a-z0-9-]+$/.test(h))",
    );
    // One browser at a time: the next session waits for this one's place.
    drop(s);
    pages.sort();
    pages.dedup();
    assert!(pages.len() > 60, "the gallery's pages: {}", pages.len());
    let own: Vec<String> = pages.into_iter().skip(part).step_by(of).collect();
    let mut presses = 0;
    let mut inside = 0;
    let mut silent = Vec::new();
    let mut left_over = Vec::new();
    for some in own.chunks(LOADS) {
        let mut s = Session::new();
        s.open(PLAIN, view);
        switch(&s, "on");
        s.add_init_script(PLANT);
        for page in some {
            s.open(&format!("{page}?capture=1"), view);
            assert!(s.eval::<bool>("window.__plant()"), "{page}: no marker");
            let mut all_pressed = false;
            for _ in 0..PRESSES {
                let (at, typed, layer): (Option<(f64, f64)>, bool, bool) = s.eval(NEXT_CONTROL);
                if typed {
                    s.type_text(MARKER);
                }
                if layer {
                    s.press("Escape");
                    continue;
                }
                let Some(at) = at else {
                    all_pressed = true;
                    break;
                };
                s.mouse_button("left", at, true);
                s.mouse_button("left", at, false);
                presses += 1;
            }
            if !all_pressed {
                left_over.push(page.clone());
            }
            inside += s.eval::<usize>("window.__inside || 0");
            // A key first: what scrolls without a person's input is no line.
            let _: bool = s.eval("(document.activeElement?.blur(), true)");
            s.press("PageDown");
            s.eval::<bool>(SCROLL_ALL);
            s.sleep_ms(700);
            let here: String = s.eval(
                "Object.entries(localStorage).filter(([k]) => k.startsWith('aba-uilog')) \
                 .flat().join('\\n')",
            );
            assert!(!holds_marker(&here), "{page}: {here}");
            if cookies(&s).contains("aba_uilog=off") {
                // "Stop recording" stands on one of the pages and was pressed.
                switch(&s, "on");
            } else if !here.contains("\"e\":") && page != PLAIN {
                // The buttons of that one take what waits away.
                silent.push(page.clone());
            }
        }
        // The last page's lines go out with it.
        s.open(PLAIN, view);
        s.sleep_ms(500);
        let all = lines(&s);
        let text = stored(&s.url("")).join("\n");
        assert!(!holds_marker(&text), "{text}");
        let count = |event| all.iter().filter(|line| word(line, "e") == event).count();
        println!(
            "slip {part}: {} pages, {} starts, {} presses, {} scrolls, {} edits, {} changes",
            some.len(),
            count("start"),
            count("press"),
            count("scroll"),
            count("edit"),
            count("change")
        );
        assert!(count("press") > some.len());
        assert!(count("scroll") > 3 && count("edit") + count("change") > 3);
    }
    assert_eq!(silent, Vec::<String>::new(), "pages without a line");
    assert_eq!(
        left_over,
        Vec::<String>::new(),
        "pages with controls that were not pressed"
    );
    assert!(inside > 0, "nothing inside a sheet or a menu was pressed");
    println!(
        "slip {part}: {} pages, {presses} presses, {inside} in a layer",
        own.len()
    );
}

#[test]
fn no_text_of_a_page_slips_into_the_log_1() {
    slip(0, 3, WIDE);
}

#[test]
fn no_text_of_a_page_slips_into_the_log_2() {
    slip(1, 3, WIDE);
}

#[test]
fn no_text_of_a_page_slips_into_the_log_3() {
    slip(2, 3, EN);
}

/// The part of the slip test that has to fail when a name is taken without its check, and an address
/// that holds the marker.
#[test]
fn a_made_name_and_an_address_give_nothing() {
    let s = recording("/recipes?demo=uilog", EN);
    let _: bool = s.eval(&format!(
        "(() => {{ const a = document.getElementById('soup'); a.dataset.ui = '{MARKER}'; \
         a.setAttribute('href', '/recipes/{MARKER}'); a.textContent = '{MARKER}'; return true; }})()"
    ));
    let new = after(&s, || tap(&s, "#soup"));
    assert_eq!(events(&new), ["press", "go"], "{new:#?}");
    assert_eq!(word(only(&new, "go"), "to"), "/recipes/:");
    assert!(only(&new, "press")["u"].is_null());
    assert!(!holds_marker(&format!("{new:?}")), "{new:#?}");
    s.assert_clean();
}

// ---- what the lines say -------------------------------------------------------------------------

#[test]
fn a_long_form_that_is_scrolled_to_save_is_four_lines_after_its_opening() {
    for (view, finger) in [(EN, true), (WIDE, false)] {
        let s = recording(APP, view);
        let new = after(&s, || {
            if finger {
                tap(&s, "#open-form");
            } else {
                s.click("#open-form");
            }
            s.wait_for("dialog.sheet[open]", 3_000);
            s.sleep_ms(1_200);
            let bottom = "(() => { const b = document.querySelector('.sheet-body'); \
                          return b.scrollTop + b.clientHeight >= b.scrollHeight - 2; })()";
            let (x, y) = s.middle(".sheet-body");
            for _ in 0..30 {
                if s.eval(bottom) {
                    break;
                }
                if finger {
                    drag(&s, (x, y + 150.0), (0.0, -300.0));
                } else {
                    wheel(&s, (x, y), 300.0);
                    s.sleep_ms(120);
                }
            }
            assert!(s.eval::<bool>(bottom), "the end of the form");
            if finger {
                tap_at(&s, s.middle("#save"));
            } else {
                s.click("#save");
            }
        });
        assert_eq!(
            events(&new),
            ["press", "open", "scroll", "press", "close"],
            "{new:#?}"
        );
        let by = if finger { "touch" } else { "mouse" };
        assert_eq!(word(&new[0], "r"), "open");
        assert_eq!(word(&new[0], "u"), "add-dish");
        assert_eq!(word(&new[0], "i"), "plus");
        assert_eq!(word(&new[0], "at"), "main/button1");
        assert_eq!(word(&new[1], "at"), "sheet1");
        assert_eq!(word(&new[1], "u"), "dish-form");
        assert_eq!(word(&new[1], "from"), "main/button1");
        let scroll = &new[2];
        assert_eq!(word(scroll, "in"), "sheet1", "{scroll}");
        assert_eq!(word(scroll, "by"), by);
        assert_eq!((&scroll["a"], &scroll["b"]), (&0.into(), &100.into()));
        assert_eq!(scroll["end"], 1);
        let screens = number(
            &s,
            "(() => { const b = document.querySelector('.sheet-body'); \
             return b.clientHeight ? (b.scrollHeight - b.clientHeight) / b.clientHeight : 0; })()",
        );
        let said = scroll["scr"].as_f64().expect("scr");
        assert!(said > 0.5, "{scroll} {screens}");
        assert_eq!(word(&new[3], "at"), "sheet1/button1", "{:#?}", new[3]);
        assert_eq!(word(&new[3], "u"), "save-dish");
        assert_eq!(word(&new[3], "r"), "close");
        assert_eq!(word(&new[3], "by"), by);
        assert_eq!(word(&new[4], "how"), "action");
        assert_eq!(new[4]["did"], 1, "{:#?}", new[4]);
        s.assert_clean();
    }
}

#[test]
fn every_way_to_close_has_its_word() {
    let s = recording(APP, EN);
    let open = |s: &Session| {
        tap(s, "#open-form");
        s.wait_for("dialog.sheet[open]", 3_000);
        s.sleep_ms(700);
    };
    type Way = (&'static str, fn(&Session));
    let ways: [Way; 6] = [
        ("button", |s| tap_at(s, s.middle(".sheet-head > .icon-btn"))),
        ("escape", |s| s.press("Escape")),
        ("outside", |s| {
            let (x, _) = s.middle("dialog.sheet");
            tap_at(s, (x, 4.0));
        }),
        ("back", |s| {
            let _: bool = s.eval("(history.back(), true)");
        }),
        // The back gesture of a phone: the browser asks the dialog to close, and no key was pressed.
        ("back", |s| {
            let _: bool = s.eval("(document.querySelector('dialog[open]').requestClose(), true)");
        }),
        ("code", |s| {
            let _: bool = s.eval("(document.querySelector('dialog[open]').close(), true)");
        }),
    ];
    for (how, close) in ways {
        let new = after(&s, || {
            open(&s);
            close(&s);
            s.wait_until("!document.querySelector('dialog[open]')", 3_000);
        });
        assert_eq!(word(only(&new, "close"), "how"), how, "{new:#?}");
        assert_eq!(word(only(&new, "close"), "k"), "sheet");
        assert!(!events(&new).contains(&"miss"), "{how}: {new:#?}");
        assert!(!events(&new).contains(&"go"), "{how}: {new:#?}");
    }
    // A menu: its item, a press beside it, its own button.
    let menu = |act: &dyn Fn()| {
        after(&s, || {
            tap(&s, ".menu > button");
            s.wait_for(".menu-list:not([hidden])", 3_000);
            s.sleep_ms(700);
            act();
        })
    };
    let item = menu(&|| tap(&s, ".menu-item"));
    assert_eq!(word(only(&item, "close"), "how"), "action", "{item:#?}");
    assert_eq!(word(&item[0], "r"), "open");
    assert_eq!(word(&item[1], "k"), "menu");
    let beside = menu(&|| tap(&s, "h1"));
    assert_eq!(
        word(only(&beside, "close"), "how"),
        "outside",
        "{beside:#?}"
    );
    assert!(!events(&beside).contains(&"miss"), "{beside:#?}");
    let own = menu(&|| tap(&s, ".menu > button"));
    assert_eq!(word(only(&own, "close"), "how"), "button", "{own:#?}");
    // A fold.
    let fold = after(&s, || {
        tap(&s, "#notes > summary");
        s.sleep_ms(900);
        tap(&s, "#notes > summary");
    });
    assert_eq!(
        events(&fold),
        ["press", "open", "press", "close"],
        "{fold:#?}"
    );
    assert_eq!(word(&fold[1], "at"), "main/fold1");
    s.assert_clean();
}

#[test]
fn a_press_that_does_nothing_is_told_apart() {
    let s = recording(APP, EN);
    let dead = after(&s, || tap(&s, "#dead"));
    assert_eq!(word(only(&dead, "press"), "r"), "none", "{dead:#?}");
    let count = after(&s, || tap(&s, "#count"));
    assert_eq!(word(only(&count, "press"), "r"), "change", "{count:#?}");
    let off = after(&s, || tap(&s, "#off"));
    assert_eq!(word(only(&off, "press"), "r"), "off", "{off:#?}");
    let miss = after(&s, || tap(&s, "#words"));
    assert_eq!(events(&miss), ["miss"], "{miss:#?}");
    assert_eq!(word(&miss[0], "at"), "main/text");
    // A button that is busy, and pressed again while it is.
    let busy = after(&s, || {
        tap(&s, "#busy");
        s.sleep_ms(1_700);
        tap(&s, "#busy");
        s.sleep_ms(1_500);
    });
    let results: Vec<&str> = busy
        .iter()
        .filter(|line| word(line, "e") == "press")
        .map(|line| word(line, "r"))
        .collect();
    assert_eq!(results, ["busy", "off"], "{busy:#?}");
    let wait = only(&busy, "wait");
    assert_eq!(word(wait, "k"), "button");
    assert!(
        wait["ms"]
            .as_u64()
            .is_some_and(|ms| (2_900..4_000).contains(&ms))
    );
    // Three presses on one place are one line.
    let three = after(&s, || {
        for _ in 0..3 {
            tap(&s, "#count");
            s.sleep_ms(200);
        }
    });
    assert_eq!(only(&three, "press")["rep"], 3, "{three:#?}");
    s.assert_clean();
}

#[test]
fn what_is_set_and_what_a_widget_tells() {
    let s = recording(APP, EN);
    let switched = after(&s, || tap(&s, "#weekly"));
    assert_eq!(events(&switched), ["press", "change"], "{switched:#?}");
    let change = &switched[1];
    assert_eq!(word(change, "k"), "switch");
    assert_eq!((&change["to"], &change["of"]), (&2.into(), &2.into()));
    assert_eq!(word(&switched[0], "at"), word(change, "at"));
    let chosen = after(&s, || {
        tap(
            &s,
            ".radio-card:nth-of-type(3), label:nth-of-type(3):has([type=radio])",
        )
    });
    let change = only(&chosen, "change");
    assert_eq!(word(change, "k"), "radio", "{chosen:#?}");
    assert_eq!((&change["to"], &change["of"]), (&3.into(), &3.into()));
    let typed = after(&s, || {
        tap(&s, "#shelf");
        s.type_text("flour");
        s.sleep_ms(300);
        s.press("Tab");
    });
    let edit = only(&typed, "edit");
    assert_eq!(word(edit, "k"), "text", "{typed:#?}");
    assert!(edit["ms"].as_u64().is_some_and(|ms| ms >= 250), "{edit}");
    assert!(!format!("{typed:?}").contains("flour"));
    let told = after(&s, || tap(&s, "#tell"));
    let note = only(&told, "note");
    assert_eq!((word(note, "at"), word(note, "k")), ("toast", "info"));
    let failed = after(&s, || tap(&s, "#fail"));
    assert_eq!(word(only(&failed, "note"), "k"), "error", "{failed:#?}");
    // In the sheet: a stepper tells one change when it rests, a slider its tenth.
    let set = after(&s, || {
        tap(&s, "#open-form");
        s.sleep_ms(700);
        tap(&s, ".stepper-controls .icon-btn:last-of-type");
        s.sleep_ms(1_700);
        s.focus(".sheet input[type=range]");
        for _ in 0..12 {
            s.press("ArrowRight");
        }
    });
    let changes: Vec<&Value> = set
        .iter()
        .filter(|line| word(line, "e") == "change")
        .collect();
    assert_eq!(changes.len(), 2, "{set:#?}");
    assert_eq!(word(changes[0], "k"), "stepper");
    assert_eq!(word(changes[1], "k"), "slider");
    assert_eq!(
        (&changes[1]["to"], &changes[1]["of"]),
        (&2.into(), &10.into())
    );
    s.assert_clean();
}

#[test]
fn another_page_says_how_it_was_reached() {
    let mut s = recording(APP, EN);
    let start = lines(&s);
    let start = only(&start, "start");
    assert_eq!(word(start, "lv"), "full");
    assert_eq!(start["win"], serde_json::json!([390, 800]));
    assert_eq!(
        word(start, "b").len(),
        8,
        "the build of a hashed program: {start}"
    );
    assert!(
        start["ms"].as_u64().is_some_and(|ms| ms < 30_000),
        "{start}"
    );
    let go = |new: Vec<Value>| {
        let line = only(&new, "go").clone();
        (
            word(&line, "p").to_string(),
            word(&line, "to").to_string(),
            word(&line, "how").to_string(),
        )
    };
    let said = |p: &str, to: &str, how: &str| (p.to_string(), to.to_string(), how.to_string());
    let tab = after(&s, || {
        tap(&s, ".app-nav a[href='/recipes'], nav a[href='/recipes']")
    });
    assert_eq!(word(only(&tab, "press"), "r"), "go");
    assert!(
        word(only(&tab, "press"), "at").starts_with("bar/"),
        "{tab:#?}"
    );
    assert_eq!(go(tab), said("/", "/recipes", "tab"));
    let link = after(&s, || tap(&s, "#soup"));
    assert_eq!(go(link), said("/recipes", "/recipes/:", "link"));
    let back = after(&s, || {
        let _: bool = s.eval("(history.back(), true)");
    });
    assert_eq!(events(&back), ["go"], "{back:#?}");
    assert_eq!(go(back), said("/recipes/:", "/recipes", "back"));
    let forward = after(&s, || {
        let _: bool = s.eval("(history.forward(), true)");
    });
    assert_eq!(go(forward), said("/recipes", "/recipes/:", "forward"));
    s.assert_clean();
    // Without patterns a page is the number of its entry.
    open_app(&mut s, "/?demo=uilog&routes=0", EN);
    let tab = after(&s, || tap(&s, "nav a[href='/recipes']"));
    assert_eq!(go(tab), said("nav1", "nav2", "tab"));
    let link = after(&s, || tap(&s, "#soup"));
    assert_eq!(go(link), said("nav2", "nav2/:", "link"));
    // On a wide screen the bar is at the side.
    open_app(&mut s, APP, WIDE);
    let tab = after(&s, || s.click("nav a[href='/recipes']"));
    assert!(
        word(only(&tab, "press"), "at").starts_with("side/"),
        "{tab:#?}"
    );
    s.assert_clean();
}

#[test]
fn a_held_button_says_so() {
    let mut s = Session::new();
    s.open(PLAIN, EN);
    switch(&s, "on");
    s.open("/data/hold-keys?capture=1", EN);
    s.sleep_ms(1_100);
    let held = after(&s, || {
        let _: bool =
            s.eval("(document.querySelector('.hold-btn').scrollIntoView({block: 'center'}), true)");
        let at = s.middle(".hold-btn");
        s.touch(0, &[at]);
        s.sleep_ms(1_500);
        s.touch(1, &[]);
    });
    let press = held
        .iter()
        .find(|line| word(line, "e") == "press")
        .unwrap_or_else(|| panic!("{held:#?}"));
    assert_eq!(
        (word(press, "k"), &press["held"]),
        ("hold", &1.into()),
        "{press}"
    );
    assert_eq!(held.iter().filter(|l| word(l, "e") == "press").count(), 1);
}

#[test]
fn a_swipe_of_the_kit_is_a_press_on_its_button() {
    let mut s = Session::new();
    s.open(PLAIN, EN);
    switch(&s, "on");
    s.open("/data/pictures", EN);
    s.sleep_ms(1_100);
    let picture = "[data-state='pictures'] .photos-open";
    let _: bool = s.eval(&format!(
        "(document.querySelector({}).scrollIntoView({{block: 'center'}}), true)",
        js_string(picture)
    ));
    s.sleep_ms(300);
    let (x, y) = s.middle(picture);
    let new = after(&s, || drag(&s, (x + 80.0, y), (-160.0, 0.0)));
    assert!(
        s.text("[data-state='pictures'] .photos-count")
            .starts_with("2 of 3"),
        "the kit took the swipe"
    );
    let press = only(&new, "press");
    assert_eq!(press["swipe"], 1, "{new:#?}");
    assert_eq!(word(press, "r"), "change", "{new:#?}");
    assert!(!events(&new).contains(&"miss"), "{new:#?}");
    // A short pull is no swipe, and no press either.
    let new = after(&s, || drag(&s, (x + 12.0, y), (-24.0, 0.0)));
    assert!(!format!("{new:?}").contains("swipe"), "{new:#?}");
    s.assert_clean();
}

#[test]
fn a_fault_and_the_clipboard_give_a_kind_and_no_text() {
    let s = recording(APP, EN);
    for (kind, script) in [
        ("script", "setTimeout(() => { throw new Error('flour'); })"),
        ("script", "Promise.reject(new Error('flour'))"),
        (
            "panic",
            "setTimeout(() => { throw new WebAssembly.RuntimeError('flour'); })",
        ),
        ("file", "new Image().src = '/flour.png'"),
        (
            "file",
            "document.body.append(Object.assign(new Image(), { src: '/flour.png' }))",
        ),
    ] {
        // A picture that is not in the page fails for nobody.
        let heard = !script.starts_with("new Image");
        let new = after(&s, || {
            let _: bool = s.eval(&format!("({script}, true)"));
        });
        let kinds: Vec<&str> = new.iter().map(|line| word(line, "k")).collect();
        let expected: &[&str] = if heard { &[kind] } else { &[] };
        assert_eq!(kinds, expected, "{script}: {new:#?}");
        assert!(new.iter().all(|line| word(line, "e") == "fault"));
        assert!(!format!("{new:?}").contains("flour"), "{new:#?}");
    }
    // Copy and paste in a field, and in one that is quiet.
    let clips = |field: &str| {
        after(&s, || {
            tap(&s, field);
            s.type_text("beans");
            s.press("Control+a");
            // The shortcut of a real keyboard runs the browser's command; here the page asks for it.
            let _: bool = s.eval("document.execCommand('copy')");
            s.sleep_ms(200);
            let _: bool = s.eval("(document.activeElement.blur(), true)");
        })
    };
    let new = clips("#shelf");
    assert_eq!(word(only(&new, "clip"), "k"), "copy", "{new:#?}");
    assert!(word(only(&new, "clip"), "at").starts_with("main/"));
    assert!(!format!("{new:?}").contains("beans"), "{new:#?}");
    assert_eq!(clips("#code"), Vec::<Value>::new());
}

#[test]
fn a_page_that_lives_gives_no_line_by_itself() {
    let s = recording("/live?demo=uilog", EN);
    let before = lines(&s).len();
    s.sleep_ms(60_000);
    assert_eq!(lines(&s).len(), before, "{:#?}", lines(&s));
    // The page is watched from the first press on; the next one within ten seconds knows it.
    let new = after(&s, || {
        tap(&s, "#dead-live");
        s.sleep_ms(2_500);
        tap(&s, "#dead-live");
    });
    let results: Vec<&str> = new.iter().map(|line| word(line, "r")).collect();
    assert_eq!(results, ["change", "live"], "{new:#?}");
    s.assert_clean();
}

#[test]
fn a_quiet_part_and_a_password_give_no_line() {
    let s = recording(APP, EN);
    let new = after(&s, || {
        for n in 0..10 {
            tap(&s, if n % 2 == 0 { "#pad-1" } else { "#pad-2" });
        }
        for field in ["#code", "#secret"] {
            for _ in 0..10 {
                tap(&s, field);
            }
            for key in [
                "1",
                "2",
                "3",
                "4",
                "5",
                "ArrowLeft",
                "Home",
                "Control+a",
                "6",
                "7",
            ] {
                s.press(key);
            }
            // Out of the field without a key.
            let _: bool = s.eval("(document.activeElement.blur(), true)");
        }
    });
    assert_eq!(s.text("#digits"), "10");
    assert_eq!(new, Vec::<Value>::new());
    s.assert_clean();
}

#[test]
fn quiet_takes_no_part_in_the_layout() {
    let mut s = Session::new();
    for view in [EN, WIDE] {
        s.open("/flows/usage-log-quiet", view);
        // The same buttons with and without `Quiet` lie at the same places of their rows.
        for font in ["", "Verdana"] {
            let places = |state: &str| -> Vec<Vec<f64>> {
                s.eval(&format!(
                    "(() => {{ document.body.style.fontFamily = {}; \
                     const row = document.querySelector(\"[data-state='{state}'] .btn-row\"); \
                     const r = row.getBoundingClientRect(); \
                     return [...row.querySelectorAll('button')].map(b => {{ \
                     const q = b.getBoundingClientRect(); \
                     return [q.left - r.left, q.top - r.top, q.width, q.height].map(Math.round); }}); }})()",
                    js_string(font)
                ))
            };
            assert_eq!(places("quiet"), places("not-quiet"));
            assert_eq!(places("quiet").len(), 3);
        }
    }
    s.assert_clean();
}

// ---- when it runs ---------------------------------------------------------------------------------

/// Counts the listeners that are passive and in the capture phase, as the log's are, and the ones
/// the page takes off again; and every kind of event that is listened to that way.
const COUNT: &str = r#"
(() => {
  window.__ears = [];
  const on = [];
  const add = EventTarget.prototype.addEventListener;
  EventTarget.prototype.addEventListener = function (type, f, o) {
    if (o && typeof o === "object" && o.passive && o.capture) { window.__ears.push(type); on.push([type, f]); }
    return add.call(this, type, f, o);
  };
  const remove = EventTarget.prototype.removeEventListener;
  EventTarget.prototype.removeEventListener = function (type, f, o) {
    const at = on.findIndex(one => one[0] === type && one[1] === f);
    if (at >= 0) on.splice(at, 1);
    return remove.call(this, type, f, o);
  };
  // The log's listeners that are still on.
  window.__on = () => on.length;
  window.__eyes = 0;
  const see = MutationObserver.prototype.observe;
  MutationObserver.prototype.observe = function (what, o) {
    if (what === document) window.__eyes++;
    return see.call(this, what, o);
  };
})();
"#;

fn ears(s: &Session) -> Vec<String> {
    s.eval("window.__ears")
}

#[test]
fn without_the_mark_nothing_happens() {
    let mut s = Session::new();
    s.add_init_script(COUNT);
    people(&s, "one");
    open_app(&mut s, APP, EN);
    let use_it = |s: &Session| {
        tap(s, "#count");
        tap(s, "#open-form");
        s.sleep_ms(400);
        s.press("Escape");
        s.sleep_ms(1_000);
    };
    let nothing = |s: &Session| {
        assert_eq!(ears(s), Vec::<String>::new());
        assert_eq!(s.eval::<u32>("window.__eyes"), 0);
        assert_eq!(asked(s), Vec::<String>::new());
        assert_eq!(keys(s), Vec::<String>::new());
    };
    use_it(&s);
    nothing(&s);
    assert!(!cookies(&s).contains("uilog"), "{}", cookies(&s));
    // An app that never records, on a device that does, although it says it asks.
    switch(&s, "on");
    open_app(&mut s, "/?demo=uilog&log=off&asks=1", EN);
    use_it(&s);
    nothing(&s);
    assert_eq!(stored(&s.url("")).len(), 0);
    // And the count does see a log.
    open_app(&mut s, APP, EN);
    assert!(ears(&s).len() > 15, "{:?}", ears(&s));
    s.assert_clean();
}

/// Counts the writes of the "off" cookie from the page.
const OFFS: &str = r#"
(() => {
  window.__offs = 0;
  const cookie = Object.getOwnPropertyDescriptor(Document.prototype, "cookie");
  Object.defineProperty(Document.prototype, "cookie", {
    configurable: true,
    get() { return cookie.get.call(this); },
    set(v) { if (String(v).startsWith("aba_uilog=off")) window.__offs++; cookie.set.call(this, v); },
  });
})();
"#;

#[test]
fn an_app_of_one_person_records_by_itself_from_its_first_page() {
    let mut s = Session::new();
    s.add_init_script(OFFS);
    s.open(PLAIN, EN);
    let asks = "/?demo=uilog&asks=1";
    // Refused in every way: one question per start and nothing is written.
    for (n, status) in [("several", "real"), ("one", "403"), ("one", "404")] {
        people(&s, n);
        answer(&s, status);
        open_app(&mut s, asks, EN);
        tap(&s, "#count");
        s.sleep_ms(1_000);
        assert_eq!(asked(&s), ["/aba/log/state"], "{n} {status}");
        assert_eq!(keys(&s), Vec::<String>::new());
        assert!(!cookies(&s).contains("aba_uilog"), "{}", cookies(&s));
    }
    people(&s, "one");
    answer(&s, "real");
    open_app(&mut s, asks, EN);
    s.wait_until("document.cookie.includes('aba_uilog=itself')", 5_000);
    let new = after(&s, || tap(&s, "#count"));
    assert_eq!(events(&new).last(), Some(&"press"), "{new:#?}");
    assert_eq!(events(&lines(&s)), ["start", "press"]);
    // Switched off: the next start neither asks nor records.
    switch(&s, "off");
    open_app(&mut s, APP, EN);
    assert_eq!(
        s.eval::<u32>("window.__offs"),
        0,
        "an app that does not ask"
    );
    open_app(&mut s, asks, EN);
    assert!(
        s.eval::<u32>("window.__offs") >= 1,
        "the off is written again"
    );
    tap(&s, "#count");
    s.sleep_ms(1_000);
    assert_eq!(asked(&s), Vec::<String>::new());
    assert_eq!(
        keys(&s)
            .iter()
            .filter(|k| k.starts_with("aba-uilog:"))
            .count(),
        0
    );
    assert!(cookies(&s).contains("aba_uilog=off"));
}

#[test]
fn an_app_that_gets_a_second_person_ends_it() {
    let mut s = Session::new();
    s.add_init_script(COUNT);
    s.open(PLAIN, EN);
    people(&s, "one");
    let asks = "/?demo=uilog&asks=1";
    open_app(&mut s, asks, EN);
    s.wait_until("document.cookie.includes('aba_uilog=itself')", 5_000);
    after(&s, || tap(&s, "#count"));
    assert!(!keys(&s).is_empty());
    assert!(s.eval::<u32>("window.__on()") > 10);
    people(&s, "several");
    // The next send is refused, and the page says no more.
    s.wait_until(
        "!Object.keys(localStorage).some(k => k.startsWith('aba-uilog:'))",
        45_000,
    );
    assert_eq!(after(&s, || tap(&s, "#count")), Vec::<Value>::new());
    // A receiver that refuses takes nothing anyway: the listeners have to be gone. The page hears of
    // the refusal with its next event.
    assert_eq!(s.eval::<u32>("window.__on()"), 0);
    assert_eq!(stored(&s.url("")).len(), 0);
    // A reload records nothing: it does not even listen.
    open_app(&mut s, asks, EN);
    tap(&s, "#count");
    s.sleep_ms(1_000);
    assert_eq!(ears(&s), Vec::<String>::new());
    assert!(!keys(&s).iter().any(|k| k.starts_with("aba-uilog:")));
    s.open(PLAIN, EN);
    s.sleep_ms(500);
    assert_eq!(stored(&s.url("")).len(), 0);
    // "Start recording" is a person's word.
    switch(&s, "on");
    open_app(&mut s, asks, EN);
    let new = after(&s, || tap(&s, "#count"));
    assert_eq!(events(&new), ["press"], "{new:#?}");
}

/// The lines of a load without what differs from one to the next.
fn plain(lines: &[Value]) -> Vec<Value> {
    lines
        .iter()
        .cloned()
        .map(|mut line| {
            if let Some(line) = line.as_object_mut() {
                for field in ["t", "s", "ms"] {
                    line.remove(field);
                }
            }
            line
        })
        .collect()
}

/// A walk with the keys only: types, goes on, saves, closes, chooses, switches, scrolls.
fn walk(s: &Session) {
    s.focus("#shelf");
    s.type_text("flour");
    s.press("a");
    s.press("Tab");
    s.press(" ");
    s.sleep_ms(300);
    s.press("Tab");
    s.press("ArrowDown");
    s.press("ArrowDown");
    s.sleep_ms(300);
    s.focus("#open-form");
    s.press("Enter");
    s.wait_for("dialog.sheet[open]", 3_000);
    s.sleep_ms(700);
    s.press("Escape");
    s.sleep_ms(700);
    s.focus("#open-form");
    s.press("Enter");
    s.sleep_ms(700);
    s.focus("#save");
    s.press("Enter");
    s.wait_until("!document.querySelector('dialog[open]')", 3_000);
    let _: bool = s.eval("(document.activeElement.blur(), true)");
    s.press("PageDown");
    s.sleep_ms(2_300);
}

#[test]
fn without_keys_a_walk_with_the_keys_leaves_no_trace() {
    let mut s = Session::new();
    s.add_init_script(COUNT);
    s.open(PLAIN, EN);
    switch(&s, "on");
    let path = "/?demo=uilog&log=nokeys";
    open_app(&mut s, path, EN);
    s.sleep_ms(2_300);
    let still = plain(&lines(&s));
    assert_eq!(events(&still), ["start"], "{still:#?}");
    let ears = ears(&s);
    assert!(ears.iter().any(|e| e == "click"));
    for key in ["keydown", "keyup", "beforeinput", "input", "copy", "paste"] {
        assert!(!ears.iter().any(|e| e == key), "it listens to {key}");
    }
    open_app(&mut s, path, EN);
    let before = lines(&s).len();
    walk(&s);
    let walked = lines(&s);
    // The first load ended with its page; the second one has its start and nothing else but what a
    // choice says, which a finger says as well.
    let new: Vec<&Value> = walked[before..].iter().collect();
    let kinds: Vec<&str> = new.iter().map(|line| word(line, "e")).collect();
    assert_eq!(kinds, Vec::<&str>::new(), "{new:#?}");
    // A finger on Save after typing: the press is there, without a hint at the typing.
    let new = after(&s, || {
        tap(&s, "#shelf");
        s.type_text("rice");
        tap(&s, "#count");
    });
    let press = new.last().expect("a press");
    assert_eq!(
        (word(press, "e"), word(press, "r")),
        ("press", "change"),
        "{new:#?}"
    );
    assert!(!format!("{new:?}").contains("live"), "{new:#?}");
    // At the strict level the same walk does show keys.
    open_app(&mut s, "/?demo=uilog&log=strict", EN);
    let before = lines(&s).len();
    walk(&s);
    let strict = lines(&s).split_off(before);
    assert!(events(&strict).contains(&"keys"), "{strict:#?}");
    s.assert_clean();
}

#[test]
fn offline_the_lines_wait_and_arrive_once() {
    let mut s = recording(APP, EN);
    s.sleep_ms(500);
    answer(&s, "500");
    after(&s, || tap(&s, "#count"));
    s.offline(true);
    after(&s, || tap(&s, "#dead"));
    assert_eq!(events(&lines(&s)), ["start", "press", "press"]);
    s.offline(false);
    // The page goes while the receiver is broken: the lines stay on the device.
    open_app(&mut s, APP, EN);
    let waits: usize = s.eval(
        "Object.keys(localStorage).filter(k => k.startsWith('aba-uilog:')) \
         .flatMap(k => localStorage.getItem(k).split('\\n').filter(Boolean)).length",
    );
    assert!(waits >= 4, "{waits}");
    answer(&s, "real");
    s.open(PLAIN, EN);
    open_app(&mut s, APP, EN);
    // What another session left goes once its newest line is a minute old.
    let pressed = || {
        let kept = stored(&s.url(""));
        kept.iter()
            .filter(|line| line.contains("\"e\":\"press\""))
            .count()
    };
    for _ in 0..130 {
        if pressed() >= 2 {
            break;
        }
        s.sleep_ms(1_000);
    }
    s.sleep_ms(1_000);
    let kept = stored(&s.url(""));
    let mut once: Vec<(String, u64)> = kept
        .iter()
        .map(|line| serde_json::from_str::<Value>(line).expect("JSON"))
        .map(|line| {
            (
                word(&line, "s").to_string(),
                line["n"].as_u64().unwrap_or(0),
            )
        })
        .collect();
    let all = once.len();
    once.sort();
    once.dedup();
    assert_eq!(once.len(), all, "{kept:#?}");
    let presses = kept
        .iter()
        .filter(|line| line.contains("\"e\":\"press\""))
        .count();
    assert_eq!(presses, 2, "{kept:#?}");
}

#[test]
fn a_flood_is_counted_and_the_page_answers() {
    const PRESSES: u64 = 500;
    let s = recording("/many?demo=uilog", WIDE);
    let places: Vec<(f64, f64)> = s.eval(
        "[...document.querySelectorAll('[data-many]')].map(b => { const r = b.getBoundingClientRect(); \
         return [r.left + r.width / 2, r.top + r.height / 2]; }).filter(p => p[1] < innerHeight - 10)",
    );
    assert!(places.len() > 40);
    let started = std::time::Instant::now();
    for n in 0..PRESSES {
        // Fifty a second, for ten seconds.
        let due = std::time::Duration::from_millis(n * 20);
        std::thread::sleep(due.saturating_sub(started.elapsed()));
        let at = places[usize::try_from(n * 7).expect("a place") % places.len()];
        s.mouse_button("left", at, true);
        s.mouse_button("left", at, false);
    }
    let took = started.elapsed();
    s.wait_until(
        &format!("document.querySelector('#shown').textContent === '{PRESSES}'"),
        5_000,
    );
    s.sleep_ms(2_000);
    // One more line carries what was lost before it.
    let all = lines(&s);
    let sum = |field: &str| -> u64 { all.iter().filter_map(|line| line[field].as_u64()).sum() };
    let presses = all.iter().filter(|line| word(line, "e") == "press").count() as u64;
    let more = all
        .iter()
        .filter_map(|line| line["rep"].as_u64())
        .map(|rep| rep - 1)
        .sum::<u64>();
    let mut said = presses + more + sum("lost");
    if said < PRESSES {
        s.sleep_ms(8_000);
        s.mouse_button("left", places[0], true);
        s.mouse_button("left", places[0], false);
        s.sleep_ms(2_000);
        let all = lines(&s);
        said = all
            .iter()
            .map(|line| {
                let press = u64::from(word(line, "e") == "press");
                press * line["rep"].as_u64().unwrap_or(1) + line["lost"].as_u64().unwrap_or(0)
            })
            .sum::<u64>()
            - 1;
    }
    println!("flood: {PRESSES} presses in {took:?}, {presses} lines");
    assert_eq!(said, PRESSES, "{} lines", all.len());
    s.assert_clean();
}

#[test]
fn an_error_ends_the_log_and_not_the_app() {
    let s = recording(APP, EN);
    after(&s, || tap(&s, "#count"));
    let before = lines(&s).len();
    let _: bool = s.eval(
        "(() => { const old = Element.prototype.matches; window.__fails = 0; \
         Element.prototype.matches = function (x) { \
         if (String(x).includes('hold-btn')) { window.__fails++; throw new Error('on purpose'); } \
         return old.call(this, x); }; return true; })()",
    );
    let shown: u32 = s.text("#shown").parse().expect("a number");
    for _ in 0..4 {
        tap(&s, "#count");
        s.sleep_ms(200);
    }
    s.wait_until(
        &format!(
            "document.querySelector('#shown').textContent === '{}'",
            shown + 4
        ),
        3_000,
    );
    tap(&s, "#open-form");
    s.wait_for("dialog.sheet[open]", 3_000);
    s.press("Escape");
    s.wait_until("!document.querySelector('dialog[open]')", 3_000);
    s.sleep_ms(2_000);
    assert_eq!(
        s.eval::<u32>("window.__fails"),
        1,
        "it stops at the first error"
    );
    assert_eq!(lines(&s).len(), before);
    s.assert_clean();
}

// ---- what hides, what closes, what goes on ------------------------------------------------------

#[test]
fn a_filter_that_hides_a_closed_fold_closes_nothing() {
    let s = recording(APP, EN);
    let new = after(&s, || {
        let _: bool = s.eval("(document.querySelector('#notes').hidden = true, true)");
        s.sleep_ms(200);
        let _: bool = s.eval("(document.querySelector('#notes').hidden = false, true)");
    });
    assert_eq!(new, Vec::<Value>::new());
    s.assert_clean();
}

#[test]
fn escape_in_a_password_field_closes_the_sheet_as_no_back_step() {
    let s = recording(APP, EN);
    tap(&s, "#open-form");
    s.wait_for("dialog.sheet[open]", 3_000);
    s.sleep_ms(900);
    let _: bool = s.eval(
        "(() => { const field = document.createElement('input'); field.type = 'password'; \
         document.querySelector('dialog[open] .sheet-body').prepend(field); field.focus(); return true; })()",
    );
    let new = after(&s, || {
        s.press("Escape");
        s.wait_until("!document.querySelector('dialog[open]')", 3_000);
    });
    assert_eq!(word(only(&new, "close"), "how"), "code", "{new:#?}");
    s.assert_clean();
}

#[test]
fn a_step_back_right_after_a_fold_closed_is_a_step_back() {
    let s = recording(APP, EN);
    let nav = "nav a[href='/recipes']";
    after(&s, || tap(&s, nav));
    after(&s, || tap(&s, ".nav-link[href='/']"));
    after(&s, || {
        tap(&s, "#notes > summary");
    });
    let new = after(&s, || {
        tap(&s, "#notes > summary");
        s.sleep_ms(60);
        let _: bool = s.eval("(history.back(), true)");
    });
    assert_eq!(word(only(&new, "go"), "how"), "back", "{new:#?}");
    s.assert_clean();
}

#[test]
fn a_refused_send_asks_once_and_goes_on_when_the_answer_is_good() {
    let s = recording("/?demo=uilog&asks=1", EN);
    post(&s, "/__harness/uilog/answer?status=403&once=1");
    after(&s, || tap(&s, "#count"));
    assert_eq!(asked(&s), Vec::<String>::new());
    // The network comes back: what waits is sent, and refused once.
    let mut s = s;
    s.offline(true);
    s.offline(false);
    s.wait_until(
        "performance.getEntriesByType('resource').some(e => e.name.includes('/aba/log/state'))",
        45_000,
    );
    s.wait_until(
        "!Object.keys(localStorage).some(k => k.startsWith('aba-uilog:'))",
        45_000,
    );
    assert_eq!(events(&lines(&s)), ["start", "press"]);
    let new = after(&s, || tap(&s, "#dead"));
    assert_eq!(events(&new), ["press"], "{new:#?}");
}

#[test]
fn a_refused_send_that_the_question_does_not_lift_ends_the_log() {
    let mut s = Session::new();
    s.add_init_script(COUNT);
    s.open(PLAIN, EN);
    switch(&s, "on");
    open_app(&mut s, "/?demo=uilog&asks=1", EN);
    assert!(s.eval::<u32>("window.__on()") > 10);
    answer(&s, "403");
    after(&s, || tap(&s, "#count"));
    s.offline(true);
    s.offline(false);
    s.wait_until("window.__on() === 0", 45_000);
    answer(&s, "real");
}

/// Chrome cleans up what the page has let go of so far, and has told the page so.
fn swept(s: &Session) {
    let _: bool = s.eval(
        "(window.__swept = false, window.__broom = new FinalizationRegistry(() => { window.__swept = true; }), \
         window.__broom.register({}, 1), true)",
    );
    for _ in 0..100 {
        s.block_on(s.page().execute(CollectGarbageParams::default()))
            .expect("the garbage collection");
        if s.eval("window.__swept") {
            return;
        }
        s.sleep_ms(50);
    }
    panic!("the clean-up was never told");
}

/// Also that the log lets go of nothing while the page goes: the clean-up of a dead closure is a
/// script, and Chrome drops a page out of its page cache when a script runs in it. What the page let
/// go of earlier is swept before, or it would do the same at a moment nobody knows.
#[test]
fn a_page_out_of_the_page_cache_begins_a_new_session() {
    let s = recording("/?demo=uilog&page-cache", EN);
    after(&s, || tap(&s, "#count"));
    swept(&s);
    let _: bool =
        s.eval("(window.__kept = true, location.assign('/flows/usage-log-outbox'), true)");
    s.wait_until("location.pathname === '/flows/usage-log-outbox'", 10_000);
    s.sleep_ms(1_000);
    let _: bool = s.eval("(history.back(), true)");
    s.wait_until("location.search.includes('demo=uilog')", 10_000);
    s.sleep_ms(1_000);
    assert!(
        s.eval::<bool>("window.__kept === true"),
        "Chrome did not keep the page: {}",
        s.eval::<String>(
            "JSON.stringify(performance.getEntriesByType('navigation')[0].notRestoredReasons ?? null)"
        )
    );
    after(&s, || tap(&s, "#dead"));
    let all = lines(&s);
    let starts: Vec<&Value> = all.iter().filter(|l| word(l, "e") == "start").collect();
    assert_eq!(starts.len(), 2, "{all:#?}");
    assert_ne!(starts[0]["s"], starts[1]["s"]);
    s.assert_clean();
}

// ---- what it costs ----------------------------------------------------------------------------

/// Adds up the time spent in every listener on the window, in timers and in observers.
const CLOCK: &str = r#"
(() => {
  window.__spent = 0;
  let depth = 0;
  const timed = (f) => function (...a) {
    if (depth++) { try { return f.apply(this, a); } finally { depth--; } }
    const t = performance.now();
    try { return f.apply(this, a); } finally { depth--; window.__spent += performance.now() - t; }
  };
  const add = EventTarget.prototype.addEventListener;
  EventTarget.prototype.addEventListener = function (type, f, o) {
    const own = o && typeof o === "object" && o.passive && o.capture && typeof f === "function";
    return add.call(this, type, own ? timed(f) : f, o);
  };
  const later = window.setTimeout;
  window.setTimeout = (f, ...a) => later(typeof f === "function" ? timed(f) : f, ...a);
  const Seen = window.MutationObserver;
  window.MutationObserver = class extends Seen { constructor(f) { super(timed(f)); } };
})();
"#;

#[test]
fn it_costs_little_on_a_slow_device() {
    /// The time of each of 50 presses, and of a hundred scroll events.
    fn measure(s: &Session) -> (f64, f64) {
        s.slow_down(4.0);
        let spent = || number(s, "window.__spent");
        let mut each = Vec::new();
        for _ in 0..50 {
            let before = spent();
            s.click("#count");
            s.sleep_ms(60);
            each.push(spent() - before);
        }
        each.sort_by(f64::total_cmp);
        s.sleep_ms(1_000);
        let before = spent();
        let events: f64 = s.eval(
            "(async () => { let n = 0; const on = () => n++; addEventListener('scroll', on, true); \
             for (let i = 0; i < 120; i++) { document.scrollingElement.scrollTop += 7; \
             await new Promise(requestAnimationFrame); } \
             removeEventListener('scroll', on, true); return n; })()",
        );
        assert!(events > 50.0, "{events} scroll events");
        let scroll = (spent() - before) / events;
        s.slow_down(1.0);
        (each[each.len() / 2], scroll)
    }
    let mut s = Session::new();
    s.add_init_script(CLOCK);
    s.open(PLAIN, EN);
    open_app(&mut s, APP, EN);
    // What the clock itself costs counts on both sides: listeners that do nothing.
    let _: bool = s.eval(
        "(['pointerdown', 'pointerup', 'click', 'scroll'].forEach(e => \
         addEventListener(e, () => {}, { passive: true, capture: true })), true)",
    );
    let (without, scroll_without) = measure(&s);
    s.open(PLAIN, EN);
    switch(&s, "on");
    open_app(&mut s, APP, EN);
    let (with, scroll_with) = measure(&s);
    println!(
        "a press: {without:.2} ms without, {with:.2} ms with; a scroll event: {scroll_without:.3} ms \
         without, {scroll_with:.3} ms with (CPU four times slower)"
    );
    // The goal is 1 ms and 0.2 ms, met with nothing else running. A busy PC took twice that, so
    // this only catches something gross.
    assert!(with - without < 5.0, "{with} ms with, {without} ms without");
    assert!(scroll_with - scroll_without < 1.0, "{scroll_with} ms");
    assert!(events(&lines(&s)).contains(&"press"));
}

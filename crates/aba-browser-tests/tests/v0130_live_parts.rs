//! 0.13.0: the parts of a server page that refresh in place (`/aba/aba-live.js`), in headless
//! Chrome under the production CSP. The driven page is `/maud/live-driven/{id}`
//! (src/maud_pages/v0130_live_parts.rs): every test takes an id of its own and says what the
//! script's next asks are answered with.
//!
//! A test does not wait out the 5 s between two rounds: it puts the page's `Date.now` forward and
//! sends the event of a page that came back to the front, which asks at once ([`poke`]).

use std::time::Duration;

use aba_browser_tests::maud_pages::v0130_live_parts::{Answer, asked, drive, loads};
use aba_browser_tests::{Session, View};

const EN: View = View::phone().lang("en");

/// Runs before the page's own code: a clock a test can put forward, a visibility it can set,
/// and a record of the `aba:live` events and of what the status region says.
const PROBE: &str = r#"
(() => {
  const real = Date.now.bind(Date);
  window.__skip = 0;
  Date.now = () => real() + window.__skip;
  window.__hidden = false;
  Object.defineProperty(document, 'visibilityState', {
    configurable: true,
    get: () => window.__hidden ? 'hidden' : 'visible',
  });
  window.__events = [];
  document.addEventListener('aba:live', e => window.__events.push(e.detail));
  window.__said = [];
  new MutationObserver(list => {
    for (const m of list) {
      const el = m.target.nodeType === 3 ? m.target.parentNode : m.target;
      if (el.matches && el.matches('.live-page [role=status]') && el.textContent) window.__said.push(el.textContent);
    }
  }).observe(document, { subtree: true, childList: true, characterData: true });
})();
"#;

fn open(id: &str, view: View) -> Session {
    let mut s = Session::new();
    s.add_init_script(PROBE);
    s.open_page(&format!("/maud/live-driven/{id}"), view);
    s
}

/// How many answers the page has had from the script's asks.
fn answers(s: &Session) -> u32 {
    s.eval(
        "performance.getEntriesByType('resource')\
         .filter(e => e.name.includes('/maud/live-driven/') && e.initiatorType === 'fetch').length",
    )
}

/// Makes the script ask now, as a page does that comes back after a while.
fn poke(s: &Session) {
    s.eval_json(
        "(() => { window.__skip += 6000; document.dispatchEvent(new Event('visibilitychange')); })()",
    );
}

/// One round: asks now, waits for the answer and for it to be put in.
fn round(s: &Session) {
    let before = answers(s);
    poke(s);
    s.wait_until(
        &format!(
            "performance.getEntriesByType('resource')\
             .filter(e => e.name.includes('/maud/live-driven/') && e.initiatorType === 'fetch').length > {before}"
        ),
        10_000,
    );
    s.sleep_ms(200);
}

fn text(s: &Session, id: &str) -> String {
    s.text(&format!("#{id}"))
}

fn said(s: &Session) -> Vec<String> {
    s.eval("window.__said")
}

fn events(s: &Session) -> Vec<String> {
    s.eval("window.__events")
}

fn truth(s: &Session, js: &str) -> bool {
    s.eval(&format!("!!({js})"))
}

fn blur(s: &Session) {
    s.eval_json("(() => { document.activeElement && document.activeElement.blur(); getSelection().removeAllRanges(); })()");
}

/// Watches the boxes of `selector` at every frame: how many different layouts there were.
fn watch_start(s: &Session, selector: &str) {
    s.eval_json(&format!(
        "(() => {{ const w = window.__watch = {{ seen: new Set(), on: true }}; \
         const read = () => {{ if (!w.on) return; \
           w.seen.add(JSON.stringify([...document.querySelectorAll({})].map(e => {{ \
             const r = e.getBoundingClientRect(); return [r.left, r.top + scrollY, r.width, r.height].map(n => Math.round(n * 10)); }}))); \
           requestAnimationFrame(read); }}; read(); }})()",
        aba_browser_tests::js_string(selector)
    ));
}

fn watch_end(s: &Session) -> usize {
    s.eval("(() => { window.__watch.on = false; return window.__watch.seen.size; })()")
}

// ---- the pages are clean ----------------------------------------------------------------------

#[test]
fn the_live_part_pages_are_clean_in_every_view() {
    let mut s = Session::new();
    s.add_init_script(PROBE);
    for view in View::all() {
        for page in ["/maud/v0130-live-parts", "/maud/live-driven/clean"] {
            s.open_page(page, view);
            assert!(s.exists(".live-page > p.live-page-line + .sr-only[role=status]"));
            assert_eq!(s.text(".live-page-line"), "");
            s.assert_clean();
            s.assert_no_overflow();
            s.screenshot(&format!("{}-{}", page.replace('/', "-"), view.slug()));
        }
    }
}

// ---- what changed is put in, the rest stays ---------------------------------------------------

#[test]
fn a_changed_part_is_put_in_and_the_rest_stays() {
    drive("changed", |d| d.value = 1);
    let s = open("changed", EN);
    s.click("#outer-fold > summary");
    s.click("#inner-fold > summary");
    s.click("[data-live=values] details:not([id]) > summary");
    blur(&s);
    s.eval_json(
        "(() => { window.__kept = ['#fixed-p', '[data-live=fixed] .gauge', '[data-live=fixed] table', \
         '[data-live=values]', '#after', '#outside', '#outer-fold'].map(q => document.querySelector(q)); \
         const wrap = document.querySelector('[data-live=table] .table-wrap'); wrap.scrollLeft = 150; \
         window.scrollTo(0, 260); window.__at = [window.scrollY, wrap.scrollLeft]; })()",
    );
    assert!(truth(&s, "window.__at[0] > 0 && window.__at[1] > 0"));
    drive("changed", |d| d.value = 2);
    round(&s);
    assert_eq!(text(&s, "value"), "Value 2");
    assert!(s.text("[data-live=table]").contains("row, value 2"));
    // What did not change is the very node it was; the part's own element stays in a changed one.
    assert!(truth(
        &s,
        "['#fixed-p', '[data-live=fixed] .gauge', '[data-live=fixed] table', '[data-live=values]', \
         '#after', '#outside', '#outer-fold'].every((q, i) => window.__kept[i] === document.querySelector(q))"
    ));
    assert_eq!(
        text(&s, "outside"),
        "Outside 1",
        "outside a part nothing changes"
    );
    assert!(truth(&s, "document.querySelector('#outer-fold').open"));
    assert!(truth(&s, "document.querySelector('#inner-fold').open"));
    assert!(truth(
        &s,
        "!document.querySelector('[data-live=values] details:not([id])').open"
    ));
    assert!(truth(
        &s,
        "window.scrollY === window.__at[0] && document.querySelector('[data-live=table] .table-wrap').scrollLeft === window.__at[1]"
    ));
    let events = events(&s);
    assert!(
        events.contains(&"values".to_string()) && events.contains(&"table".to_string()),
        "{events:?}"
    );
    assert!(!events.contains(&"fixed".to_string()), "{events:?}");
    // A fold the person closed again stays closed.
    s.click("#inner-fold > summary");
    blur(&s);
    drive("changed", |d| d.value = 3);
    round(&s);
    assert_eq!(text(&s, "value"), "Value 3");
    assert!(truth(&s, "!document.querySelector('#inner-fold').open"));
    s.assert_clean();
}

#[test]
fn a_counted_id_the_page_already_has_gets_a_tail() {
    let s = open("ids", EN);
    let gauge: String = s.eval("document.querySelector('[data-live=fixed] [id^=gauge-]').id");
    let held = gauge.clone();
    drive("ids", |d| {
        d.value = 2;
        d.echo = Some(held);
    });
    round(&s);
    assert_eq!(text(&s, "value"), "Value 2");
    assert!(truth(
        &s,
        "new Set([...document.querySelectorAll('[id]')].map(e => e.id)).size === document.querySelectorAll('[id]').length"
    ));
    // What pointed to the id inside the new content points to its new name.
    assert!(truth(
        &s,
        "document.getElementById(document.querySelector('[data-live=values] .echo-ref').getAttribute('aria-labelledby'))\
         .closest('[data-live]').dataset.live === 'values'"
    ));
    assert_eq!(
        s.eval::<String>("document.querySelector('[data-live=fixed] [id^=gauge-]').id"),
        gauge
    );
}

// ---- a part the person is in waits ------------------------------------------------------------

/// Sets the next value, rounds, checks that `values` was held back while `table` was not, then
/// lets go with `release` and checks that the next round puts it in.
fn held_back(s: &Session, id: &str, value: u32, what: &str, release: &str) {
    drive(id, |d| d.value = value);
    round(s);
    assert_eq!(
        text(s, "value"),
        format!("Value {}", value - 1),
        "{what}: the part was replaced"
    );
    assert!(
        s.text("[data-live=table]")
            .contains(&format!("row, value {value}")),
        "{what}: the other parts are still put in"
    );
    s.eval_json(&format!("(() => {{ {release} }})()"));
    round(s);
    assert_eq!(
        text(s, "value"),
        format!("Value {value}"),
        "{what}: after it was let go"
    );
}

#[test]
fn a_part_with_the_focus_or_a_selection_waits() {
    drive("focus", |d| d.value = 1);
    let s = open("focus", EN);
    s.click("#inside-button");
    held_back(&s, "focus", 2, "the focus", "document.activeElement.blur()");

    s.eval_json(
        "(() => { const r = document.createRange(); r.selectNodeContents(document.querySelector('#select-me')); \
         getSelection().removeAllRanges(); getSelection().addRange(r); })()",
    );
    held_back(
        &s,
        "focus",
        3,
        "a selection",
        "getSelection().removeAllRanges()",
    );

    // A selection that only reaches into the part holds it back too.
    s.eval_json(
        "(() => { const r = document.createRange(); r.setStart(document.querySelector('#outside'), 0); \
         r.setEnd(document.querySelector('#value').firstChild, 3); \
         getSelection().removeAllRanges(); getSelection().addRange(r); })()",
    );
    held_back(
        &s,
        "focus",
        4,
        "a selection that reaches in",
        "getSelection().removeAllRanges()",
    );
    s.assert_clean();
}

#[test]
fn a_part_with_a_press_a_dialog_a_popover_or_a_changed_field_waits() {
    drive("held", |d| d.value = 1);
    let s = open("held", EN);
    s.eval_json(
        "(() => { document.querySelector('#select-me').dispatchEvent(new PointerEvent('pointerdown', \
         { bubbles: true, pointerId: 7, buttons: 1 })); })()",
    );
    held_back(
        &s,
        "held",
        2,
        "a pressed pointer",
        "window.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, pointerId: 7 }))",
    );

    s.eval_json("document.querySelector('#dlg').show()");
    blur(&s);
    held_back(
        &s,
        "held",
        3,
        "an open dialog",
        "document.querySelector('#dlg').close()",
    );

    s.eval_json("document.querySelector('#pop').showPopover()");
    blur(&s);
    held_back(
        &s,
        "held",
        4,
        "an open popover",
        "document.querySelector('#pop').hidePopover()",
    );

    s.click("#part-field");
    s.type_text("a note");
    blur(&s);
    held_back(
        &s,
        "held",
        5,
        "a changed field",
        "const f = document.querySelector('#part-field'); f.value = ''",
    );
    s.assert_clean();
}

// ---- a failed round changes nothing -----------------------------------------------------------

#[test]
fn a_failed_round_leaves_every_value() {
    drive("failed", |d| d.value = 1);
    let mut s = open("failed", EN);
    let answered = [
        ("500", Answer::Error),
        ("a redirect to another path", Answer::Redirect),
        ("not HTML", Answer::Text),
        ("no .live-page", Answer::NoPage),
    ];
    let mut value = 1;
    for (what, answer) in answered {
        value += 1;
        drive("failed", |d| {
            d.value = value;
            d.answer = answer;
        });
        round(&s);
        assert_eq!(text(&s, "value"), format!("Value {}", value - 1), "{what}");
        assert!(
            truth(
                &s,
                "document.querySelector('#value') !== null && document.querySelector('.live-page-line').textContent === ''"
            ),
            "{what}"
        );
        drive("failed", |d| d.answer = Answer::Page);
        round(&s);
        assert_eq!(text(&s, "value"), format!("Value {value}"), "after {what}");
    }
    drive("failed", |d| d.value = 40);
    s.offline(true);
    poke(&s);
    s.sleep_ms(1000);
    assert_eq!(text(&s, "value"), format!("Value {value}"), "offline");
    s.offline(false);
    round(&s);
    assert_eq!(text(&s, "value"), "Value 40");
    s.assert_clean_except_loads(&["/maud/live-driven/"]);
}

#[test]
fn an_answer_that_hangs_is_given_up_after_15_seconds() {
    drive("hangs", |d| {
        d.value = 1;
        d.answer = Answer::Hang;
    });
    let s = open("hangs", EN);
    poke(&s);
    s.sleep_ms(1500);
    assert_eq!(asked("hangs").len(), 1);
    // One round at a time: another nudge while it waits asks nothing.
    poke(&s);
    s.sleep_ms(1500);
    assert_eq!(asked("hangs").len(), 1);
    drive("hangs", |d| {
        d.value = 2;
        d.answer = Answer::Page;
    });
    // Given up after 15 s, and the next round 5 s later.
    s.wait_until(
        "document.querySelector('#value').textContent === 'Value 2'",
        22_000,
    );
    let asks = asked("hangs");
    let gap = asks[1].duration_since(asks[0]);
    assert!(
        gap >= Duration::from_secs(19) && gap < Duration::from_secs(25),
        "{gap:?}"
    );
}

// ---- when it asks -----------------------------------------------------------------------------

#[test]
fn it_asks_every_5_seconds_and_never_while_hidden_or_gone() {
    let s = open("when", EN);
    s.sleep_ms(12_500);
    let asks = asked("when");
    assert_eq!(asks.len(), 2, "{asks:?}");
    let gap = asks[1].duration_since(asks[0]);
    assert!(
        gap >= Duration::from_millis(4900) && gap < Duration::from_millis(6500),
        "{gap:?}"
    );

    s.eval_json("(() => { window.__hidden = true; document.dispatchEvent(new Event('visibilitychange')); })()");
    s.sleep_ms(1000);
    let hidden = asked("when").len();
    s.sleep_ms(7000);
    assert_eq!(asked("when").len(), hidden, "asked while hidden");
    // Back after more than 5 s: at once.
    s.eval_json("(() => { window.__hidden = false; document.dispatchEvent(new Event('visibilitychange')); })()");
    s.sleep_ms(1200);
    assert_eq!(asked("when").len(), hidden + 1);

    s.eval_json("window.dispatchEvent(new PageTransitionEvent('pagehide', { persisted: true }))");
    s.sleep_ms(1000);
    let gone = asked("when").len();
    s.sleep_ms(6500);
    assert_eq!(asked("when").len(), gone, "asked after pagehide");
    s.eval_json("window.dispatchEvent(new PageTransitionEvent('pageshow', { persisted: true }))");
    s.sleep_ms(1200);
    assert_eq!(asked("when").len(), gone + 1);
    s.assert_clean();
}

#[test]
fn two_parts_with_one_key_stop_the_script() {
    drive("twice", |d| d.twice = true);
    let s = open("twice", EN);
    poke(&s);
    s.sleep_ms(6000);
    assert!(asked("twice").is_empty());
    let problems = s.problems();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].contains("aba-live") && problems[0].contains("fixed"),
        "{problems:?}"
    );
}

// ---- other keys -------------------------------------------------------------------------------

#[test]
fn a_new_key_reloads_the_page_once() {
    drive("keys", |d| d.value = 1);
    let s = open("keys", EN);
    s.eval_json("window.__mark = 1");
    drive("keys", |d| d.extra = true);
    poke(&s);
    s.wait_loaded(
        "window.__mark === undefined && document.querySelector('#extra') !== null",
        25_000,
    );
    assert_eq!(loads("keys"), 2);
    // Same keys from now on: no more reloads, the parts are exchanged.
    drive("keys", |d| d.value = 2);
    round(&s);
    assert_eq!(text(&s, "value"), "Value 2");
    round(&s);
    assert_eq!(loads("keys"), 2);
    s.assert_clean();
}

#[test]
fn the_same_other_keys_do_not_reload_twice_within_a_minute() {
    drive("flap", |d| {
        d.value = 1;
        d.flap = true;
    });
    let s = open("flap", EN);
    s.eval_json("window.__mark = 1");
    poke(&s);
    // The asks have a part the loaded page lacks: one reload, and then no other.
    s.wait_loaded("window.__mark === undefined", 25_000);
    assert_eq!(loads("flap"), 2);
    s.eval_json("window.__mark = 2");
    drive("flap", |d| d.value = 2);
    round(&s);
    assert_eq!(
        text(&s, "value"),
        "Value 2",
        "the parts both have are exchanged"
    );
    round(&s);
    assert!(truth(&s, "window.__mark === 2"));
    assert_eq!(loads("flap"), 2);
    s.assert_clean();
}

#[test]
fn a_reload_waits_for_the_person() {
    drive("waits", |d| d.value = 1);
    let s = open("waits", EN);
    s.eval_json("window.__mark = 1");
    s.click("#outside-field");
    drive("waits", |d| {
        d.extra = true;
        d.value = 2;
    });
    round(&s);
    assert!(truth(&s, "window.__mark === 1"), "the focus is in a field");
    // Meanwhile the parts both have are put in.
    assert_eq!(text(&s, "value"), "Value 2");
    s.type_text("search");
    blur(&s);
    round(&s);
    assert!(
        truth(&s, "window.__mark === 1"),
        "the field holds what was typed"
    );
    s.eval_json("document.querySelector('#outside-field').value = ''");
    s.eval_json(
        "(() => { const r = document.createRange(); r.selectNodeContents(document.querySelector('#outside')); \
         getSelection().addRange(r); })()",
    );
    round(&s);
    assert!(truth(&s, "window.__mark === 1"), "a selection");
    blur(&s);
    s.eval_json("document.querySelector('#dlg').showModal()");
    round(&s);
    assert!(truth(&s, "window.__mark === 1"), "an open dialog");
    s.eval_json("document.querySelector('#dlg').close()");
    blur(&s);
    assert_eq!(loads("waits"), 1);
    poke(&s);
    s.wait_loaded(
        "window.__mark === undefined && document.querySelector('#extra') !== null",
        25_000,
    );
    assert_eq!(loads("waits"), 2);
}

// ---- the page's age ---------------------------------------------------------------------------

#[test]
fn an_old_page_says_so_once_and_moves_nothing() {
    let view = View::small_phone().lang("de");
    drive("stale", |d| d.value = 1);
    let s = open("stale", view);
    round(&s);
    watch_start(
        &s,
        "#after, .live-page-line, [data-live=values], [data-live=table]",
    );
    drive("stale", |d| d.age = 400);
    round(&s);
    assert_eq!(
        s.text(".live-page-line"),
        "Seit 6 Minuten nicht aktualisiert"
    );
    assert!(truth(
        &s,
        "document.querySelector('.live-page').classList.contains('stale')"
    ));
    assert!(truth(
        &s,
        "getComputedStyle(document.querySelector('.live-page-line > .icon')).visibility === 'visible'"
    ));
    assert_eq!(said(&s), ["Seit 6 Minuten nicht aktualisiert"]);
    // The minutes count on, and the line is said once, when it begins.
    drive("stale", |d| d.age = 480);
    round(&s);
    assert_eq!(
        s.text(".live-page-line"),
        "Seit 8 Minuten nicht aktualisiert"
    );
    assert_eq!(said(&s), ["Seit 6 Minuten nicht aktualisiert"]);
    assert_eq!(
        s.text(".live-page [role=status]"),
        "Seit 6 Minuten nicht aktualisiert"
    );
    drive("stale", |d| d.age = 0);
    round(&s);
    assert_eq!(s.text(".live-page-line"), "");
    assert!(truth(
        &s,
        "!document.querySelector('.live-page').classList.contains('stale')"
    ));
    assert_eq!(s.text(".live-page [role=status]"), "");
    assert_eq!(watch_end(&s), 1, "the line moved something");
    // A device whose clock is an hour ahead: the answer's Date puts it right.
    s.eval_json("window.__skip += 3600000");
    round(&s);
    assert_eq!(s.text(".live-page-line"), "");
    s.assert_clean();
}

#[test]
fn a_page_that_is_old_when_it_loads_says_so_and_asks_at_once() {
    drive("old", |d| d.age = 1000);
    let s = open("old", EN);
    assert_eq!(s.text(".live-page-line"), "Not updated for 16 minutes");
    assert_eq!(said(&s), ["Not updated for 16 minutes"]);
    s.sleep_ms(1500);
    assert_eq!(asked("old").len(), 1, "asked at once");
    // A job that stopped: the answer is old too, so the line stays.
    assert_eq!(s.text(".live-page-line"), "Not updated for 16 minutes");
    drive("old", |d| d.age = 0);
    round(&s);
    assert_eq!(s.text(".live-page-line"), "");
    s.assert_clean();
}

/// The runner's font (DejaVu Sans; Verdana, about as wide, where that is not installed), put on the
/// page as the CSP allows.
const WIDE_FONT: &str = "(() => { const sheet = new CSSStyleSheet(); \
    sheet.replaceSync('* { font-family: \"DejaVu Sans\", Verdana, sans-serif !important; }'); \
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet]; })()";

#[test]
fn the_line_is_one_line_at_320_px_in_a_wide_font() {
    for (id, legible, palette) in [("wide", false, "aba"), ("wide-legible", true, "contrast")] {
        let view = View::small_phone().lang("de").palette(palette);
        drive(id, |d| d.value = 1);
        let s = open(id, view);
        if legible {
            s.eval_json("document.documentElement.classList.add('legible')");
        }
        s.eval_json(WIDE_FONT);
        round(&s);
        watch_start(&s, "#after, .live-page-line");
        // A page a week old: the longest line a page says.
        drive(id, |d| d.age = 7 * 24 * 3600);
        round(&s);
        assert_eq!(
            s.text(".live-page-line"),
            "Seit 10080 Minuten nicht aktualisiert"
        );
        assert_eq!(watch_end(&s), 1, "{id}");
        let fits: bool = s.eval(
            "(() => { const t = document.querySelector('.live-page-text'); return t.scrollWidth <= t.clientWidth; })()",
        );
        assert!(fits, "{id}: the words are cut");
        s.assert_no_overflow();
        s.screenshot(&format!("live-stale-{id}"));
    }
}

#[test]
fn the_line_shows_in_forced_colours() {
    drive("forced", |d| d.age = 400);
    let mut s = open("forced", EN);
    s.forced_colors(true);
    assert_eq!(s.text(".live-page-line"), "Not updated for 6 minutes");
    assert!(truth(
        &s,
        "getComputedStyle(document.querySelector('.live-page-line > .icon')).visibility === 'visible'"
    ));
    s.screenshot("live-stale-forced");
    s.assert_clean();
}

// ---- what a screen reader hears ---------------------------------------------------------------

#[test]
fn the_words_of_a_part_are_said_once_per_change() {
    drive("words", |d| {
        d.value = 1;
        d.say = Some("3 of 12 checks fail".into());
    });
    let s = open("words", EN);
    round(&s);
    assert!(
        said(&s).is_empty(),
        "nothing is said at the start: {:?}",
        said(&s)
    );
    drive("words", |d| {
        d.value = 2;
        d.say = Some("2 of 12 checks fail".into());
        d.say_table = Some("Table changed.".into());
        d.scripted = true;
    });
    round(&s);
    assert_eq!(said(&s), ["2 of 12 checks fail; Table changed"]);
    assert_eq!(
        s.attr("[data-live=values]", "data-say").as_deref(),
        Some("2 of 12 checks fail")
    );
    round(&s);
    assert_eq!(said(&s).len(), 1, "said once: {:?}", said(&s));
    // The words change though nothing else does: said.
    drive("words", |d| d.say = Some("1 of 12 checks fail".into()));
    round(&s);
    assert_eq!(
        said(&s).last().map(String::as_str),
        Some("1 of 12 checks fail")
    );
    // A part that stops having words is silent.
    drive("words", |d| d.say = None);
    round(&s);
    assert_eq!(said(&s).len(), 2);
    assert_eq!(s.attr("[data-live=values]", "data-say"), None);
    // The script in the new content did not run, and the CSP saw nothing.
    assert!(truth(
        &s,
        "window.__boom === undefined && !document.querySelector('[data-live] script')"
    ));
    s.assert_clean();
}

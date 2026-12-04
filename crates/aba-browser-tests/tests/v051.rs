//! The fixes of 0.5.1 (no API change): the harness (a click only on the topmost element, service
//! workers that start, a page parsed to the end, any address in a view, an allow list for
//! problems, offline), words that stay whole in the segmented bar, the tab bar and the radio row,
//! and the layout check's hyphen rule and its run off Windows. Each test fails without its fix.

use std::panic::{AssertUnwindSafe, catch_unwind};

use aba_browser_tests::{Session, View, js_string};

/// The panic text of `f`, or `None` when it did not panic.
fn panic_text(f: impl FnOnce()) -> Option<String> {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result = catch_unwind(AssertUnwindSafe(f));
    std::panic::set_hook(hook);
    result.err().map(|e| {
        e.downcast_ref::<String>()
            .cloned()
            .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default()
    })
}

fn hash(s: &Session) -> String {
    s.eval("location.hash")
}

/// `[left, top, width, height]` of every element matching `selector`.
fn rects(s: &Session, selector: &str) -> Vec<[f64; 4]> {
    s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => {{ const r = e.getBoundingClientRect(); \
         return [r.left, r.top, r.width, r.height]; }})",
        js_string(selector)
    ))
}

/// Every element matching `selector` starts on the same line.
fn assert_one_row(s: &Session, selector: &str, count: usize, at: &str) {
    let boxes = rects(s, selector);
    assert_eq!(boxes.len(), count, "{selector} at {at}");
    for b in &boxes {
        assert!(
            (b[1] - boxes[0][1]).abs() < 0.5,
            "{selector}: a second row at {at}: {boxes:?}"
        );
    }
}

/// The element matching `selector` does not scroll sideways (its content fits).
fn assert_not_scrolled(s: &Session, selector: &str, at: &str) {
    let (scroll, client): (f64, f64) = s.eval(&format!(
        "(() => {{ const e = document.querySelector({}); return [e.scrollWidth, e.clientWidth]; }})()",
        js_string(selector)
    ));
    assert!(
        scroll <= client + 0.5,
        "{selector} scrolls sideways at {at}: {scroll} in {client}"
    );
}

// ---- the harness ------------------------------------------------------------------------------

#[test]
fn a_click_lands_on_the_element_or_names_what_covers_it() {
    let mut s = Session::new();
    s.open_page("/__harness/covered", View::phone());
    // Free: clicked where it is.
    s.click("#free");
    assert_eq!(hash(&s), "#free-hit");
    // In a narrow scrolling frame scrolled away from it: its middle is in the window, but there
    // the page lies beside the frame. A hit on the page is no hit on the link, so the link is
    // scrolled into the frame's view first and the click reaches it (it went to the page before:
    // any element the link sits in counted as a hit).
    let (left, frame_right): (f64, f64) = s.eval(
        "[document.querySelector('#clipped').getBoundingClientRect().left, \
         document.querySelector('#frame').getBoundingClientRect().right]",
    );
    assert!(
        left > frame_right,
        "the link starts outside the frame's view: {left} {frame_right}"
    );
    s.click("#clipped");
    assert_eq!(hash(&s), "#clipped-hit", "the click went to the page");
    // Just above the bottom edge under the fixed bar: scrolled to the middle first, so the click
    // reaches the link and not the bar (it landed on the bar before 0.5.1).
    let low_top: f64 = s.eval("document.querySelector('#low').getBoundingClientRect().top");
    assert!(
        low_top > 800.0 - 72.0 && low_top < 800.0,
        "the link sits under the bar: {low_top}"
    );
    s.click("#low");
    assert_eq!(hash(&s), "#low-hit", "the click went to the bar");
    // Covered by another element wherever it is scrolled: refused, naming the cover.
    let text = panic_text(|| s.click("#covered")).expect("a click on a covered link panics");
    assert!(
        text.contains("covered by div#cover.harness-cover"),
        "the cover is named: {text}"
    );
    assert_eq!(hash(&s), "#low-hit", "nothing was clicked");
    s.assert_clean();
}

#[test]
fn a_service_worker_starts_and_answers_and_offline_stops_the_network() {
    let mut s = Session::new();
    s.open_page("/__harness/sw", View::phone());
    // The registration resolves and the worker is ready (it stayed pending before 0.5.1: the
    // worker waited for a debugger that never resumed it).
    s.wait_until("document.documentElement.dataset.sw === 'ready'", 10_000);
    // A page in its scope is the worker's answer, not the network's.
    s.open_page("/__harness/sw-page", View::phone());
    assert_eq!(s.text("#by"), "the worker");
    // Offline: the page's own requests fail, the worker's answer still comes.
    s.offline(true);
    let online: String = s.eval(
        "fetch('/aba/aba-theme.css', { cache: 'no-store' }).then(() => 'online', () => 'offline')",
    );
    assert_eq!(online, "offline");
    s.reload();
    assert_eq!(s.text("#by"), "the worker");
    s.offline(false);
    let online: String = s.eval(
        "fetch('/aba/aba-theme.css', { cache: 'no-store' }).then(() => 'online', () => 'offline')",
    );
    assert_eq!(online, "online");
    // The one fetch made offline on purpose may be logged as a failed load (the log event can
    // come after the reload): nothing else.
    s.assert_clean_except(&["net::ERR_INTERNET_DISCONNECTED"]);
}

#[test]
fn wait_loaded_waits_for_the_rest_of_a_slow_page() {
    let mut s = Session::new();
    s.open_page("/maud", View::phone());
    // A new page that comes in two parts, as a server's answer to a form can: its first element
    // is there 800 ms before the rest. wait_loaded waits for the end (a wait for the element
    // alone read the page before its later part, the Linux CI's race).
    let _: bool = s.eval("(location.href = '/__harness/slow', true)");
    s.wait_loaded("document.querySelector('#first') !== null", 10_000);
    assert!(s.exists("#later"), "the later part is there");
    s.assert_clean();
}

#[test]
fn open_url_takes_any_address_in_a_view_and_clean_allows_named_problems() {
    let mut s = Session::new();
    let url = s.url("/maud/blocks?lang=en");
    s.open_url(&url, View::small_phone().dark());
    let seen: (String, f64, bool) =
        s.eval("[location.href, innerWidth, matchMedia('(prefers-color-scheme: dark)').matches]");
    assert_eq!(seen.0, url, "the address as given, no query added");
    assert_eq!(seen.1, 320.0);
    assert!(seen.2, "the dark scheme is emulated");
    s.assert_clean();
    // A page with problems: refused by assert_clean, passed by an allow list that names them.
    let page = s.url("/__harness/csp-violation");
    s.open_url(&page, View::desktop());
    s.wait_until("(window.__abaCsp || []).length >= 2", 5_000);
    assert!(panic_text(|| s.assert_clean()).is_some());
    s.assert_clean_except(&["CSP:", "Content Security Policy"]);
    let text = panic_text(|| s.assert_clean_except(&["/api/"])).expect("other problems fail");
    assert!(text.contains("CSP:"), "{text}");
}

#[test]
fn the_word_probe_allows_a_break_after_a_hyphen_only() {
    let mut s = Session::new();
    s.open_page("/maud/blocks?lang=en", View::small_phone());
    // A narrow box of the page's own, with a hyphenated word and an unbroken one.
    let probe = |text: &str| -> Vec<String> {
        let _: bool = s.eval(&format!(
            "(() => {{ const p = document.createElement('p'); p.id = 'probe'; \
             p.textContent = {}; document.body.append(p); \
             return true; }})()",
            js_string(text)
        ));
        let sheet: bool = s.eval(
            "(() => { const css = new CSSStyleSheet(); \
             css.replaceSync('#probe { width: 4.5em; overflow-wrap: anywhere; hyphens: manual; }'); \
             document.adoptedStyleSheets = [...document.adoptedStyleSheets, css]; return true; })()",
        );
        assert!(sheet);
        let found = s.broken_words("#probe");
        let _: bool = s.eval("(document.querySelector('#probe').remove(), true)");
        found
    };
    // "Wochen-Ende" breaks after its hyphen: allowed.
    let after_hyphen = probe("Wochen-Ende");
    assert!(after_hyphen.is_empty(), "{after_hyphen:?}");
    // "Wochenendplan" breaks inside: found.
    assert_eq!(probe("Wochenendplan"), vec!["Wochenendplan".to_string()]);
}

#[test]
fn screen_reader_text_in_a_cell_scrolled_out_of_view_stays_in_the_frame() {
    let mut s = Session::new();
    s.open_page("/maud/table", View::small_phone().lang("en"));
    let wrap = "[data-state='table-wide'] .table-wrap";
    let (scroll, client): (f64, f64) = s.eval(&format!(
        "(() => {{ const e = document.querySelector({}); return [e.scrollWidth, e.clientWidth]; }})()",
        js_string(wrap)
    ));
    assert!(scroll > client + 100.0, "the table is wider than its frame");
    // An app's words for a screen reader in the last cell, out of view to the right (a sort
    // state in a header): placed in the scrolling frame, not on the page (the page was 434 px
    // wide at 390 px before 0.5.1).
    let _: bool = s.eval(&format!(
        "(() => {{ const cell = document.querySelector({}); const t = document.createElement('span'); \
         t.className = 'sr-only'; t.textContent = 'sorted, rising'; cell.append(t); return true; }})()",
        js_string(&format!("{wrap} thead th:last-child"))
    ));
    s.assert_no_overflow();
    s.assert_clean();
}

// ---- scripts/measure-layout.ps1 ---------------------------------------------------------------

/// Runs the layout check of the repo against `url` with `args`, on any system with pwsh (no
/// `-Chrome`: the script finds the browser itself, from ABA_CHROME or the PATH); its exit code
/// and its table.
fn measure_layout(url: &str, args: &[&str]) -> (i32, String) {
    let script = aba_browser_tests::repo_root()
        .join("scripts")
        .join("measure-layout.ps1");
    let out = std::process::Command::new("pwsh")
        .args(["-NoProfile", "-NonInteractive", "-File"])
        .arg(&script)
        .arg("-Url")
        .arg(url)
        .args(args)
        .env("ABA_CHROME", aba_browser_tests::chrome_path())
        .stdin(std::process::Stdio::null())
        .output()
        .expect("pwsh runs the layout check");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code().unwrap_or(-1), text)
}

#[test]
fn the_layout_check_counts_a_break_after_a_hyphen_as_no_fault() {
    let s = Session::new();
    // Prose whose hyphenated words break after their hyphens at every width: no fault (each was
    // a broken word before 0.5.1), and the breaks are counted in the AtHyphen column.
    let (code, text) = measure_layout(&s.url("/__harness/hyphens"), &["-NoFixture"]);
    assert_eq!(code, 0, "{text}");
    assert!(!text.contains("FAIL"), "{text}");
    assert!(text.contains("AtHyphen"), "{text}");
    let rows: Vec<&str> = text
        .lines()
        .filter(|l| l.trim_end().ends_with(" ok"))
        .collect();
    assert_eq!(rows.len(), 5, "five widths: {text}");
}

#[test]
fn the_layout_check_passes_its_fixture_with_the_tab_bar_and_the_bars_of_0_5_1() {
    let s = Session::new();
    // The maud gallery's index has the shell (main, .page and the tab bar) the fixture fills: the
    // segmented bar of four, the radio row of six and the German tab bar keep their words whole.
    let (code, text) = measure_layout(&s.url("/maud?lang=de"), &[]);
    assert_eq!(code, 0, "{text}");
    assert!(!text.contains("FAIL"), "{text}");
}

// ---- words that stay whole ------------------------------------------------------------------

#[test]
fn four_segmented_choices_keep_their_words_whole_whichever_is_chosen() {
    let mut s = Session::new();
    for view in [
        View::small_phone(),
        View::small_phone().lang("en").dark(),
        View::new(360),
        View::phone(),
        View::phone().lang("en"),
        View::desktop(),
    ] {
        s.open("/existing/choice", view);
        for name in ["segmented-four", "segmented-four-card"] {
            let bar = format!("[data-state='{name}'] .segmented-options");
            for i in 1..=4 {
                let button = format!("{bar} button:nth-child({i})");
                s.click(&button);
                s.wait_until(
                    &format!(
                        "document.querySelector({}).getAttribute('aria-pressed') === 'true'",
                        js_string(&button)
                    ),
                    2_000,
                );
                let at = format!("{name}, choice {i}, {}", view.slug());
                // "Wahnsinnig" and the chosen "Medium" broke in the middle before 0.5.1.
                let broken = s.broken_words(&bar);
                assert!(broken.is_empty(), "words broken in {at}: {broken:?}");
                assert_one_row(&s, &format!("{bar} button"), 4, &at);
                assert_not_scrolled(&s, &bar, &at);
                let place = rects(&s, &format!("[data-state='{name}'] .segmented"))[0];
                let whole = rects(&s, &bar)[0];
                assert!(
                    whole[2] <= place[2] + 0.5,
                    "wider than its place at {at}: {whole:?} in {place:?}"
                );
            }
        }
        s.assert_no_overflow();
        s.screenshot(&format!("segmented-four-{}", view.slug()));
    }
    s.assert_clean();
}

/// The gallery's shell with `?long=<query>` in `view`: `count` tabs in one row inside the screen,
/// every label whole and inside its tab, and every icon inside its tab.
fn assert_tab_bar_fits(s: &mut Session, query: &str, view: View, count: usize) {
    s.open(&format!("/existing/shell?long={query}"), view);
    let at = format!("long={query} at {}", view.slug());
    let broken = s.broken_words(".nav");
    assert!(broken.is_empty(), "tab labels broken at {at}: {broken:?}");
    let tabs = rects(s, ".nav-list .nav-link");
    assert_eq!(tabs.len(), count);
    for t in &tabs {
        assert!(
            t[0] >= -0.5 && t[0] + t[2] <= f64::from(view.width) + 0.5,
            "a tab outside the screen at {at}: {tabs:?}"
        );
    }
    assert_one_row(s, ".nav-list .nav-link", count, &at);
    assert_not_scrolled(s, ".nav-list", &at);
    // Every label and every icon stays inside its tab.
    for part in [".nav-label", ".icon"] {
        let inner = rects(s, &format!(".nav-list .nav-link {part}"));
        assert_eq!(inner.len(), count, "{part} at {at}");
        for (r, tab) in inner.iter().zip(&tabs) {
            assert!(
                r[0] >= tab[0] - 0.5 && r[0] + r[2] <= tab[0] + tab[2] + 0.5,
                "{part} out of its tab at {at}: {r:?} in {tab:?}"
            );
        }
    }
    s.assert_no_overflow();
    s.screenshot(&format!("tab-bar-long-{query}-{}", view.slug()));
}

#[test]
fn german_tab_labels_stay_whole_at_320_and_360_px() {
    let mut s = Session::new();
    for (query, view) in [
        ("de", View::new(320)),
        ("de", View::new(360)),
        ("de", View::new(390).dark()),
        ("1", View::new(320).lang("en")),
    ] {
        // "Einstellungen" broke as "Einstellung" / "en" before 0.5.1.
        assert_tab_bar_fits(&mut s, query, view, 5);
    }
    s.assert_clean();
}

#[test]
fn seven_tabs_with_icons_fit_a_phone_from_320_px() {
    let mut s = Session::new();
    for view in [View::new(320), View::new(360), View::new(390).dark()] {
        // Short words: the icon's pill set every tab's minimum (52 px from 360 px up), and a bar
        // of seven ran off a 360 px phone with its last tab cut (the 0.5.1 review). The drawing
        // stays 24 px wide.
        assert_tab_bar_fits(&mut s, "seven", view, 7);
        let drawn = rects(&s, ".nav-list .nav-link .icon");
        for r in &drawn {
            assert!(
                r[2] >= 24.0 - 0.5,
                "an icon squeezed at {}: {drawn:?}",
                view.slug()
            );
        }
    }
    s.assert_clean();
}

#[test]
fn a_long_hint_in_the_radio_row_stays_whole_in_both_twins() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::new(360), View::phone().dark()] {
        let at = view.slug();
        s.open("/widgets/choice-rating-radio", view);
        let row = "[data-state='radio-group-row-long'] .radio-group.inline";
        // "großartig" broke in its sixth of the card before 0.5.1.
        let broken = s.broken_words(row);
        assert!(broken.is_empty(), "words broken at {at}: {broken:?}");
        assert_one_row(&s, &format!("{row} .radio-card"), 6, &at);
        s.assert_no_overflow();
        s.screenshot(&format!("radio-row-long-{at}"));

        s.open_page("/maud/choice-radio-row", view);
        let row = "[data-state='radio-row-long'] .radio-group.inline";
        let broken = s.broken_words(row);
        assert!(broken.is_empty(), "maud: words broken at {at}: {broken:?}");
        assert_one_row(&s, &format!("{row} .radio-card"), 6, &at);
        s.assert_no_overflow();
        s.screenshot(&format!("maud-radio-row-long-{at}"));
    }
    s.assert_clean();
}

/// The radio row matching `row` has its six cards on more than one line, every word whole.
fn assert_wrapped(s: &Session, row: &str, at: &str) {
    let broken = s.broken_words(row);
    assert!(
        broken.is_empty(),
        "words broken in {row} at {at}: {broken:?}"
    );
    let cards = rects(s, &format!("{row} .radio-card"));
    assert_eq!(cards.len(), 6, "{row} at {at}");
    assert!(
        cards.iter().any(|c| c[1] > cards[0][1] + 0.5),
        "{row}: no second line at {at}: {cards:?}"
    );
    let row_box = rects(s, row)[0];
    for c in &cards {
        assert!(
            c[0] >= row_box[0] - 0.5 && c[0] + c[2] <= row_box[0] + row_box[2] + 0.5,
            "{row}: a card sticks out at {at}: {c:?} in {row_box:?}"
        );
    }
}

#[test]
fn when_the_words_do_not_fit_the_segmented_bar_scrolls_and_the_radio_row_wraps() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::phone().dark()] {
        let at = view.slug();
        // Six long words: the bar keeps them whole in one row and scrolls sideways inside its
        // place (its last resort), the page stays as wide as the phone.
        s.open("/existing/choice", view);
        let bar = "[data-state='segmented-six-long'] .segmented-options";
        let broken = s.broken_words(bar);
        assert!(broken.is_empty(), "words broken at {at}: {broken:?}");
        assert_one_row(&s, &format!("{bar} button"), 6, &at);
        let (scroll, client, overflow): (f64, f64, String) = s.eval(&format!(
            "(() => {{ const e = document.querySelector({}); \
             return [e.scrollWidth, e.clientWidth, getComputedStyle(e).overflowX]; }})()",
            js_string(bar)
        ));
        assert!(
            scroll > client + 0.5,
            "the words fit at {at}, nothing to scroll"
        );
        assert!(
            overflow == "auto" || overflow == "scroll",
            "the bar cannot be scrolled at {at}: overflow-x {overflow}"
        );
        let place = rects(&s, "[data-state='segmented-six-long'] .segmented")[0];
        let whole = rects(&s, bar)[0];
        assert!(
            whole[2] <= place[2] + 0.5,
            "wider than its place at {at}: {whole:?} in {place:?}"
        );
        // The last choice can be scrolled into view and chosen.
        s.click(&format!("{bar} button:nth-child(6)"));
        s.wait_until(
            &format!(
                "document.querySelector({}).getAttribute('aria-pressed') === 'true'",
                js_string(&format!("{bar} button:nth-child(6)"))
            ),
            2_000,
        );
        s.assert_no_overflow();
        s.screenshot(&format!("segmented-six-long-{at}"));

        // Six long hints: the row wraps onto a second line inside its card, in both twins.
        s.open("/widgets/choice-rating-radio", view);
        assert_wrapped(
            &s,
            "[data-state='radio-group-row-wrap'] .radio-group.inline",
            &at,
        );
        s.assert_no_overflow();
        s.screenshot(&format!("radio-row-wrap-{at}"));
        s.open_page("/maud/choice-radio-row", view);
        assert_wrapped(&s, "[data-state='radio-row-wrap'] .radio-group.inline", &at);
        s.assert_no_overflow();
        s.screenshot(&format!("maud-radio-row-wrap-{at}"));
    }
    s.assert_clean();
}

//! 0.10.0: the log, the check list, the QR code, the device's sensors, the sounds, the screen and
//! the high legibility mode, in headless Chrome under the production CSP. The Leptos pages are in
//! `pages/tools.rs` of the gallery, the maud twins stand on `/maud/tools`. What a real device
//! gives (a position, a compass, a voice, a wake lock) is a stub here.

use aba_browser_tests::{Session, View, js_string};

const EN: View = View::phone().lang("en");
const PALETTES: [&str; 5] = ["aba", "ember", "ocean", "plum", "contrast"];
const PAGES: [&str; 7] = [
    "/data/log-tail",
    "/data/check-list",
    "/data/qr-code",
    "/data/device",
    "/data/sound",
    "/data/screen",
    "/data/legible",
];

fn at(name: &str, rest: &str) -> String {
    format!("[data-state='{name}'] {rest}")
}

/// The text of the first element at `selector` holds `want`.
fn says(selector: &str, want: &str) -> String {
    format!(
        "document.querySelector({})?.textContent.includes({})",
        js_string(selector),
        js_string(want)
    )
}

// ---- the pages are clean ----------------------------------------------------------------------

#[test]
fn the_pages_are_clean_in_every_view() {
    for page in PAGES {
        let mut s = Session::new();
        s.check_page(page);
    }
    let mut s = Session::new();
    for view in View::all() {
        s.open_page("/maud/tools", view);
        s.assert_clean();
        s.assert_no_overflow();
        s.screenshot(&format!("maud-tools-{}", view.slug()));
    }
}

#[test]
fn the_pages_are_clean_in_every_palette() {
    for page in PAGES {
        let mut s = Session::new();
        for palette in PALETTES {
            let view = View::small_phone().palette(palette);
            for view in [view.light(), view.dark()] {
                s.open(page, view);
                s.assert_no_overflow();
                s.screenshot(&format!("{}-{}", page.replace('/', "-"), view.slug()));
                s.assert_clean();
            }
        }
    }
}

/// Every element `selector` finds is a finger wide and high.
fn assert_target(s: &Session, selector: &str) {
    let sizes: Vec<(f64, f64)> = s.eval(&format!(
        "[...document.querySelectorAll({})].map(e => {{ const r = e.getBoundingClientRect(); return [r.width, r.height]; }})",
        js_string(selector)
    ));
    assert!(!sizes.is_empty(), "{selector}");
    let small = sizes.iter().any(|(w, h)| *w < 44.0 || *h < 43.9);
    assert!(!small, "{selector}: {sizes:?}");
}

// ---- log tail ---------------------------------------------------------------------------------

#[test]
fn a_log_follows_until_somebody_scrolls_up() {
    let mut s = Session::new();
    s.open("/data/log-tail", EN);
    let lines = at("log", ".log-lines");
    let below = format!(
        "(e => e.scrollHeight - e.clientHeight - e.scrollTop)(document.querySelector({}))",
        js_string(&lines)
    );
    let last = format!(
        "document.querySelector({}).lastElementChild.textContent",
        js_string(&lines)
    );
    s.wait_until(&format!("{below} < 2"), 3000);
    let one: String = s.eval(&last);
    s.wait_until(
        &format!("{last} !== {} && {below} < 2", js_string(&one)),
        3000,
    );
    // Up: it stays where it is although lines come.
    let _: bool = s.eval(&format!(
        "(() => {{ document.querySelector({}).scrollTop -= 300; return true; }})()",
        js_string(&lines)
    ));
    s.wait_for(&at("log", ".log-foot .btn"), 3000);
    let top: f64 = s.eval(&format!(
        "document.querySelector({}).scrollTop",
        js_string(&lines)
    ));
    s.sleep_ms(900);
    let still: f64 = s.eval(&format!(
        "document.querySelector({}).scrollTop",
        js_string(&lines)
    ));
    assert_eq!(top, still);
    assert!(
        s.text(&at("log", ".log-state"))
            .contains("Not at the newest line")
    );
    assert_target(&s, &at("log", ":is(.log-foot .btn, .icon-btn)"));
    s.click(&at("log", ".log-foot .btn"));
    s.wait_until(&format!("{below} < 2"), 3000);
    s.sleep_ms(400);
    assert!(!s.exists(&at("log", ".log-foot .btn")));
    let focus: bool = s.eval(&format!(
        "document.activeElement === document.querySelector({})",
        js_string(&lines)
    ));
    assert!(focus, "the button is gone, the lines have the focus");
    s.assert_clean();
}

#[test]
fn the_maud_log_starts_at_its_newest_line() {
    let mut s = Session::new();
    s.open_page("/maud/tools", EN);
    let seen: bool = s.eval(&format!(
        "(() => {{ const e = document.querySelector({}); const box = e.getBoundingClientRect(), last = e.querySelector('.log-line:last-child').getBoundingClientRect(); \
         return e.scrollHeight > e.clientHeight && last.bottom <= box.bottom && last.top >= box.top; }})()",
        js_string(&at("log", ".log-lines"))
    ));
    assert!(seen);
}

#[test]
fn a_log_pauses_counts_and_filters() {
    let mut s = Session::new();
    s.open("/data/log-tail", EN);
    let node = s.ax_of(&at("log", ".log-lines"));
    assert_eq!((node.role.as_str(), node.name.as_str()), ("log", "Station"));
    let count = |s: &Session| s.count(&at("log", ".log-line"));
    s.click(&at("log", ".icon-btn[aria-label='Pause']"));
    s.wait_until(&says(&at("log", ".log-state"), "Paused, 2 new lines"), 4000);
    let paused = count(&s);
    s.sleep_ms(600);
    assert_eq!(count(&s), paused);
    // The filter works on the lines that stand still.
    s.focus(&at("log", "input"));
    s.type_text("PUMP on");
    s.wait_until(
        &format!(
            "document.querySelectorAll({}).length < {paused}",
            js_string(&at("log", ".log-line"))
        ),
        3000,
    );
    let all: bool = s.eval(&format!(
        "[...document.querySelectorAll({})].every(e => e.textContent.includes('pump on'))",
        js_string(&at("log", ".log-line"))
    ));
    assert!(all);
    s.type_text(" nothing");
    s.wait_until(&says(&at("log", ".log-none"), "No line matches"), 3000);
    s.click(&at("log", ".icon-btn[aria-label='Continue']"));
    s.wait_until(
        &format!("!({})", says(&at("log", ".log-state"), "Paused")),
        3000,
    );
    assert!(
        s.text(&at("log-still", ".log-none"))
            .contains("No lines yet")
    );
    assert_eq!(s.count(&at("log-still", ".log-line")), 3);
    s.assert_clean();
}

#[test]
fn a_log_that_is_gone_before_its_frame_breaks_nothing() {
    let mut s = Session::new();
    // A hidden page draws no frames: they are held back here.
    s.add_init_script(
        "{ window.__frames = []; const raf = window.requestAnimationFrame; \
         window.requestAnimationFrame = f => window.__hold ? (__frames.push(f), 0) : raf.call(window, f); }",
    );
    s.open("/data/log-tail", EN);
    let _: bool = s.eval("window.__hold = true");
    s.wait_until("__frames.length > 0", 5000);
    let _: bool = s.eval("(document.querySelector('a.gallery-home').click(), true)");
    s.wait_until("!document.querySelector('.log')", 5000);
    let _: bool = s.eval(
        "(() => { window.__hold = false; const all = __frames; window.__frames = []; \
         for (const f of all) f(performance.now()); return true; })()",
    );
    s.sleep_ms(300);
    s.assert_clean();
    // The app still runs.
    let _: bool = s.eval("(history.back(), true)");
    s.wait_for(".log .log-line", 5000);
    s.assert_clean();
}

// ---- check list -------------------------------------------------------------------------------

#[test]
fn a_check_list_goes_in_its_order_and_keeps_the_times() {
    let mut s = Session::new();
    s.open("/data/check-list", EN);
    let item = |n: usize| at("check-list", &format!("li:nth-child({n}) .check-item"));
    let left = at("check-list", ".checks-left");
    assert_eq!(s.text(&left), "4 of 4 left");
    assert_eq!(s.attr(&item(2), "aria-disabled").as_deref(), Some("true"));
    // One that is not next does nothing.
    s.click(&item(3));
    s.sleep_ms(100);
    assert_eq!(s.text(&left), "4 of 4 left");
    s.focus(&item(1));
    s.press(" ");
    s.wait_until(&says(&left, "3 of 4 left"), 3000);
    let node = s.ax_of(&item(1));
    assert_eq!(node.role, "checkbox");
    assert_eq!(node.prop("checked"), "true");
    assert!(node.name.starts_with("Valve closed"), "{}", node.name);
    let time = s.text(&at("check-list", "li:nth-child(1) .check-time"));
    assert_eq!(time.len(), 8, "{time}");
    s.click(&item(2));
    s.wait_until(&says(&left, "2 of 4 left"), 3000);
    // Only the last tick can be taken back.
    assert_eq!(s.attr(&item(1), "aria-disabled").as_deref(), Some("true"));
    s.click(&item(2));
    s.wait_until(&says(&left, "3 of 4 left"), 3000);
    assert_eq!(
        s.text(&at("check-list", "li:nth-child(1) .check-time")),
        time
    );
    for n in 2..=4 {
        s.click(&item(n));
    }
    s.wait_until(&says(&left, "All 4 done"), 3000);
    assert_target(&s, ".check-item");
    // Start over asks once more.
    s.click(&at("check-list", ".confirm-inline .btn"));
    s.wait_until(
        &says(
            &at("check-list", ".confirm-inline"),
            "Take back every tick?",
        ),
        3000,
    );
    // The focus goes to Cancel a moment after the question shows, and may scroll the page for it: a
    // press aimed before that lands on what stands there now.
    s.wait_until(
        &format!(
            "document.activeElement.matches({})",
            js_string(&at("check-list", ".confirm-inline .btn:not(.danger)"))
        ),
        3000,
    );
    assert_eq!(s.text(&left), "All 4 done");
    s.click(&at("check-list", ".confirm-inline .btn.danger"));
    s.wait_until(&says(&left, "4 of 4 left"), 3000);
    s.assert_clean();
}

#[test]
fn a_check_list_in_any_order() {
    let mut s = Session::new();
    s.open("/data/check-list", EN);
    let left = at("check-list-free", ".checks-left");
    assert_eq!(s.text(&left), "2 of 3 left");
    s.click(&at("check-list-free", "li:nth-child(3) .check-item"));
    s.wait_until(&says(&left, "1 of 3 left"), 3000);
    s.click(&at("check-list-free", "li:nth-child(2) .check-item"));
    s.wait_until(&says(&left, "2 of 3 left"), 3000);
}

#[test]
fn the_maud_check_list_posts_the_item() {
    let mut s = Session::new();
    s.open_page("/maud/tools", EN);
    s.click(&at("check-list", "li:nth-child(2) .check-item"));
    s.wait_posted(&["item=1"]);
    s.open_page("/maud/tools", EN);
    s.click(&at("check-list", "form > .btn"));
    s.wait_posted(&["reset=1"]);
    s.open_page("/maud/tools", EN);
    assert_target(&s, ".check-item");
}

// ---- QR code ----------------------------------------------------------------------------------

/// Puts `clipboard.writeText` into `window.__copied`, or lets it fail.
fn clipboard(works: bool) -> String {
    format!(
        "Object.defineProperty(navigator, 'clipboard', {{ value: {{ writeText: t => {{ window.__copied = t; return {works} ? Promise.resolve() : Promise.reject(new Error('no')); }} }} }});"
    )
}

#[test]
fn a_qr_code_is_sharp_dark_on_light_and_large_enough_everywhere() {
    let mut s = Session::new();
    for view in [View::small_phone().dark(), View::phone(), View::desktop()] {
        s.open("/data/qr-code", view.lang("en"));
        // [width, height, px a module], of each code.
        let codes: Vec<(f64, f64, f64)> = s.eval(
            "[...document.querySelectorAll('.qr-code')].map(e => { const r = e.getBoundingClientRect(); return [r.width, r.height, r.width / e.viewBox.baseVal.width]; })",
        );
        assert_eq!(codes.len(), 3, "{codes:?}");
        for (w, h, module) in codes {
            assert!((w - h).abs() < 0.6, "{w} {h}");
            assert!(module >= 3.0, "{module} px a module at {}", view.width);
        }
        let colours: Vec<String> = s.eval(
            "['rect', 'path'].map(e => getComputedStyle(document.querySelector('.qr-code ' + e)).fill)",
        );
        assert_eq!(colours, ["rgb(255, 255, 255)", "rgb(0, 0, 0)"]);
    }
    let node = s.ax_of(&at("qr-code", ".qr-code"));
    assert_eq!(node.name, "QR code: This station");
    assert!(
        s.text(&at("qr-code-long", ".qr-none"))
            .contains("too long for a QR code")
    );
    s.assert_clean();
}

#[test]
fn the_text_beside_a_qr_code_is_copied() {
    for works in [true, false] {
        let mut s = Session::new();
        s.add_init_script(&clipboard(works));
        s.open("/data/qr-code", EN);
        s.click(&at("qr-code", ".qr-text .btn"));
        let said = at("qr-code", ".qr-said");
        let want = if works { "Copied" } else { "Not copied" };
        s.wait_until(&says(&said, want), 3000);
        let copied: String = s.eval("window.__copied");
        assert_eq!(copied, "https://example.org/station");
        if works {
            s.wait_until(&format!("!({})", says(&said, "Copied")), 6000);
        }
        s.assert_clean();
    }
}

// ---- position and heading ---------------------------------------------------------------------

const POSITION: &str = "window.__geo = { asked: 0, cleared: [] }; \
    Object.defineProperty(navigator, 'geolocation', { value: { \
      watchPosition: (ok, no) => { __geo.asked++; __geo.ok = ok; __geo.no = no; return 40 + __geo.asked; }, \
      clearWatch: id => __geo.cleared.push(id) } });";

fn state_is(name: &str, class: &str) -> String {
    format!(
        "document.querySelector({}).classList.contains({})",
        js_string(&at(name, ".access")),
        js_string(class)
    )
}

#[test]
fn a_position_is_asked_for_by_a_press_and_every_answer_is_a_state() {
    let mut s = Session::new();
    s.add_init_script(POSITION);
    s.open("/data/device", EN);
    let button = at("position", ".btn");
    assert_eq!(s.eval::<u32>("__geo.asked"), 0, "nothing asks by itself");
    s.click(&button);
    s.wait_until(&state_is("position", "asking"), 3000);
    assert_eq!(s.eval::<u32>("__geo.asked"), 1);
    let _: bool = s.eval(
        "(__geo.ok({ timestamp: 5, coords: { latitude: 48.123456, longitude: 11.5, accuracy: 6.4, altitude: null, speed: null } }), true)",
    );
    s.wait_until(&state_is("position", "granted"), 3000);
    assert_eq!(s.text("#fix"), "48.1235, 11.5000");
    assert_eq!(
        s.text(&at("position", ".access-state")),
        "On. Accurate to 6 m."
    );
    assert_eq!(s.attr(&button, "aria-pressed").as_deref(), Some("true"));
    // The device loses it: the last fix stays, the state says so. It comes back by itself.
    let _: bool = s.eval("(__geo.no({ code: 2 }), true)");
    s.wait_until(&state_is("position", "unavailable"), 3000);
    assert_eq!(s.text("#fix"), "48.1235, 11.5000");
    let _: bool = s.eval(
        "(__geo.ok({ timestamp: 9, coords: { latitude: 1, longitude: 2, accuracy: 3 } }), true)",
    );
    s.wait_until(&state_is("position", "granted"), 3000);
    // Off again.
    s.click(&button);
    s.wait_until(&state_is("position", "not-asked"), 3000);
    assert_eq!(s.text("#fix"), "");
    assert_eq!(s.eval::<Vec<u32>>("__geo.cleared"), [41]);
    // Off while the device cannot find it: the watch still runs, so the button is pressed.
    s.click(&button);
    s.wait_until("__geo.asked === 2", 3000);
    let _: bool = s.eval("(__geo.no({ code: 3 }), true)");
    s.wait_until(&state_is("position", "unavailable"), 3000);
    assert_eq!(s.attr(&button, "aria-pressed").as_deref(), Some("true"));
    s.click(&button);
    s.wait_until(&state_is("position", "not-asked"), 3000);
    assert_eq!(s.eval::<Vec<u32>>("__geo.cleared"), [41, 42]);
    // A no.
    s.click(&button);
    s.wait_until("__geo.asked === 3", 3000);
    let _: bool = s.eval("(__geo.no({ code: 1 }), true)");
    s.wait_until(&state_is("position", "refused"), 3000);
    assert_eq!(s.attr(&button, "aria-pressed").as_deref(), Some("false"));
    assert!(s.text(&at("position", ".access-state")).contains("Refused"));
    assert_target(&s, &button);
    s.assert_clean();
}

#[test]
fn a_page_without_a_secure_address_says_so() {
    let mut s = Session::new();
    s.add_init_script("Object.defineProperty(window, 'isSecureContext', { value: false });");
    s.open("/data/device", EN);
    for name in ["position", "heading"] {
        s.click(&at(name, ".access .btn"));
        s.wait_until(&state_is(name, "not-secure"), 3000);
    }
    assert!(
        s.text(&at("heading", ".access-state"))
            .contains("secure address")
    );
}

fn turn(alpha: f64) -> String {
    format!(
        "(window.dispatchEvent(new DeviceOrientationEvent('deviceorientationabsolute', {{ absolute: true, alpha: {alpha}, beta: 0, gamma: 0 }})), true)"
    )
}

#[test]
fn a_heading_comes_after_a_press_and_turns_the_pointer() {
    let mut s = Session::new();
    // A browser that does not ask for a permission.
    s.add_init_script("delete DeviceOrientationEvent.requestPermission;");
    s.open("/data/device", EN);
    let _: bool = s.eval(&turn(90.0));
    s.sleep_ms(100);
    assert_eq!(s.text("#heading"), "", "nobody listens before the press");
    s.click(&at("heading", ".access .btn"));
    s.wait_until(&state_is("heading", "asking"), 3000);
    let _: bool = s.eval(&turn(270.0));
    s.wait_until(&state_is("heading", "granted"), 3000);
    assert_eq!(s.text("#heading"), "90");
    assert!(
        s.text(&at("heading", ".pointer-turn")).contains("48°"),
        "{}",
        s.text(&at("heading", ".pointer-turn"))
    );
    s.click(&at("heading", ".access .btn"));
    s.wait_until(&state_is("heading", "not-asked"), 3000);
    let _: bool = s.eval(&turn(10.0));
    s.sleep_ms(100);
    assert_eq!(s.text("#heading"), "");
    // A device without a compass says nothing: after three seconds that is what it is.
    s.click(&at("heading", ".access .btn"));
    s.wait_until(&state_is("heading", "unavailable"), 5000);
    s.assert_clean();
}

#[test]
fn a_phone_that_asks_first_can_say_no_or_yes() {
    let mut s = Session::new();
    s.add_init_script(
        "window.__say = 'denied'; DeviceOrientationEvent.requestPermission = () => Promise.resolve(window.__say);",
    );
    s.open("/data/device", EN);
    let button = at("heading", ".access .btn");
    s.click(&button);
    s.wait_until(&state_is("heading", "refused"), 3000);
    let _: bool = s.eval("(window.__say = 'granted', true)");
    s.click(&button);
    s.wait_until(&state_is("heading", "asking"), 3000);
    // An iPhone gives the heading itself, and how far off it may be.
    let _: bool = s.eval(
        "(() => { const e = new Event('deviceorientationabsolute'); e.webkitCompassHeading = 123.4; e.webkitCompassAccuracy = 10; window.dispatchEvent(e); return true; })()",
    );
    s.wait_until(&state_is("heading", "granted"), 3000);
    assert_eq!(s.text("#heading"), "123");
}

// ---- sounds -----------------------------------------------------------------------------------

/// Counts the tones that sound, each with its start and its end in the context's time (the earlier
/// end when it is stopped at once), and puts a voice in the place of the device's.
const SOUNDS: &str = "window.__s = { tones: [], said: [], cancelled: 0 }; \
    { const start = OscillatorNode.prototype.start, stop = OscillatorNode.prototype.stop; \
      OscillatorNode.prototype.start = function (t) { this.__from = t; return start.call(this, t); }; \
      OscillatorNode.prototype.stop = function (t) { if (t !== undefined) { this.__tone = [this.__from, t, this.frequency.value]; __s.tones.push(this.__tone); } else if (this.__tone) this.__tone[1] = Math.min(this.__tone[1], this.context.currentTime); return t === undefined ? stop.call(this) : stop.call(this, t); }; } \
    const speech = Object.getPrototypeOf(window.speechSynthesis); \
    speech.getVoices = () => window.__voices || []; \
    speech.speak = u => { __s.said.push(u.text); window.__utterance = u; }; \
    speech.cancel = () => { __s.cancelled++; };";

#[test]
fn two_cues_never_sound_at_once() {
    let mut s = Session::new();
    s.add_init_script(SOUNDS);
    s.open("/data/sound", EN);
    s.click("#two-tones");
    s.wait_until("__s.tones.length === 3", 5000);
    let tones: Vec<(f64, f64, f64)> = s.eval("__s.tones");
    assert_eq!(
        tones.iter().map(|t| t.2).collect::<Vec<_>>(),
        [880.0, 880.0, 440.0]
    );
    // The next cue waits by the page's clock, the tones run by the audio one, which may be behind:
    // what is left of a beep is stopped then, so most of it has sounded.
    for pair in tones.windows(2) {
        assert!(pair[0].1 <= pair[1].0, "{tones:?}");
        assert!(pair[1].0 - pair[0].0 >= 0.1, "{tones:?}");
    }
    s.wait_until(
        "document.querySelector('[data-playing]').dataset.playing === 'false'",
        5000,
    );
    // The test button plays too.
    s.click(&at("sound", ".sound .btn"));
    s.wait_until("__s.tones.length === 4", 3000);
    s.assert_clean();
}

#[test]
fn a_phrase_needs_a_voice_of_the_device_and_is_two_tones_without_one() {
    let mut s = Session::new();
    s.add_init_script(SOUNDS);
    s.open("/data/sound", EN);
    s.click("#say");
    s.wait_until("__s.tones.length === 2", 3000);
    assert_eq!(s.eval::<usize>("__s.said.length"), 0);
}

#[test]
fn a_phrase_that_is_stopped_tells_its_end_to_nobody() {
    let mut s = Session::new();
    s.add_init_script(SOUNDS);
    // A voice of the device, and phrases that take it.
    s.add_init_script(
        "window.__voices = [Object.create(SpeechSynthesisVoice.prototype, \
         { lang: { value: 'en-GB' }, localService: { value: true } })]; \
         window.SpeechSynthesisUtterance = class { constructor(text) { this.text = text; } };",
    );
    s.open("/data/sound", EN);
    s.click("#say");
    s.wait_until("__s.said.length === 1", 3000);
    assert_eq!(s.eval::<String>("typeof __utterance.onend"), "function");
    s.click("#hush");
    s.wait_until("__s.cancelled === 1", 3000);
    // What the browser does a moment later.
    let _: bool = s.eval("(__utterance.onend?.(), __utterance.onerror?.(), true)");
    s.sleep_ms(300);
    s.assert_clean();
    // The next one is heard, and its end is.
    s.click("#say");
    s.wait_until("__s.said.length === 2", 3000);
    let _: bool = s.eval("(__utterance.onend(), true)");
    s.wait_until(
        "document.querySelector('[data-playing]').dataset.playing === 'false'",
        2000,
    );
    s.assert_clean();
}

#[test]
fn muted_nothing_sounds_and_the_switch_ends_what_does() {
    let mut s = Session::new();
    s.add_init_script(SOUNDS);
    s.open("/data/sound", EN);
    s.click("#two-tones");
    s.wait_until(
        "document.querySelector('[data-playing]').dataset.playing === 'true'",
        3000,
    );
    let switch = at("sound", ".sound input[role=switch]");
    s.focus(&switch);
    s.press(" ");
    s.wait_until(
        "document.querySelector('[data-playing]').dataset.playing === 'false'",
        1000,
    );
    s.sleep_ms(900);
    let before: usize = s.eval("__s.tones.length");
    assert_eq!(before, 2, "the second cue is forgotten");
    s.click("#two-tones");
    s.sleep_ms(300);
    assert_eq!(s.eval::<usize>("__s.tones.length"), before);
    let node = s.ax_of(&switch);
    assert_eq!(
        (node.role.as_str(), node.name.as_str()),
        ("switch", "Sound")
    );
    assert!(s.exists(&at("sound", ".sound input[type=range]:disabled")));
}

#[test]
fn before_a_press_the_page_says_that_the_browser_waits() {
    let mut s = Session::new();
    s.add_init_script(SOUNDS);
    s.open("/data/sound", EN);
    // A script's click is no press of a person.
    let _: bool = s.eval("(document.querySelector('#two-tones').click(), true)");
    let state = at("sound", ".access-state");
    s.wait_until(&says(&state, "until a button was pressed"), 3000);
    assert_eq!(s.eval::<usize>("__s.tones.length"), 0);
    s.click(&at("sound", ".sound .btn"));
    s.wait_until("__s.tones.length > 0", 3000);
    s.wait_until(&format!("!({})", says(&state, "pressed")), 3000);
}

// ---- the screen -------------------------------------------------------------------------------

/// A wake lock that works, or one that refuses; `__lock` counts.
fn wake_lock(works: bool) -> String {
    format!(
        "window.__lock = {{ asked: 0, released: 0 }}; \
         Object.defineProperty(navigator, 'wakeLock', {{ value: {{ request: () => {{ __lock.asked++; \
           if (!{works}) return Promise.reject(new DOMException('no', 'NotAllowedError')); \
           const l = new EventTarget(); l.release = () => {{ __lock.released++; l.dispatchEvent(new Event('release')); return Promise.resolve(); }}; \
           __lock.last = l; return Promise.resolve(l); }} }} }});"
    )
}

#[test]
fn the_screen_stays_on_while_the_view_is_open() {
    let mut s = Session::new();
    s.add_init_script(&wake_lock(true));
    s.open("/data/screen", EN);
    assert_eq!(s.eval::<u32>("__lock.asked"), 0);
    s.click("#open-view");
    let state = at("keep-awake-view", ".access-state");
    s.wait_until(&says(&state, "The screen stays on."), 3000);
    // The page was away and is back: asked again.
    let _: bool =
        s.eval("(document.dispatchEvent(new Event('visibilitychange', { bubbles: true })), true)");
    s.wait_until("__lock.asked === 2", 3000);
    // The browser lets go by itself: the page says so.
    s.wait_until(&says(&state, "The screen stays on."), 3000);
    let _: bool = s.eval("(__lock.last.dispatchEvent(new Event('release')), true)");
    s.wait_until(&says(&state, "refuses"), 3000);
    let released: u32 = s.eval("__lock.released");
    s.click("#open-view");
    s.wait_until(&format!("__lock.released === {}", released + 1), 3000);
    // As a switch.
    let switch = at("keep-awake", "input[role=switch]");
    s.focus(&switch);
    s.press(" ");
    s.wait_until(&says(&at("keep-awake", ".access-state"), "stays on"), 3000);
    s.press(" ");
    s.wait_until(
        &says(&at("keep-awake", ".access-state"), "may turn off"),
        3000,
    );
    s.assert_clean();
}

#[test]
fn a_browser_that_refuses_or_cannot_says_so() {
    for (script, want) in [
        (wake_lock(false), "The browser refuses"),
        (
            "Object.defineProperty(navigator, 'wakeLock', { value: undefined });".to_string(),
            "This browser cannot",
        ),
    ] {
        let mut s = Session::new();
        s.add_init_script(&script);
        s.open("/data/screen", EN);
        s.click("#open-view");
        s.wait_until(&says(&at("keep-awake-view", ".access-state"), want), 3000);
        s.assert_clean();
    }
}

#[test]
fn the_full_screen_is_a_switch_and_a_refusal_is_said() {
    let mut s = Session::new();
    s.open("/data/screen", EN);
    let button = at("full-screen", ".btn");
    s.click(&button);
    s.wait_until(
        "document.fullscreenElement === document.documentElement",
        5000,
    );
    s.wait_until(
        &format!(
            "document.querySelector({}).getAttribute('aria-pressed') === 'true'",
            js_string(&button)
        ),
        3000,
    );
    s.click(&button);
    s.wait_until("document.fullscreenElement === null", 5000);
    s.click("#part .btn");
    s.wait_until("document.fullscreenElement?.id === 'part'", 5000);
    // It stands on the page's ground, not on the browser's black, and scrolls.
    let look: Vec<String> = s.eval(
        "(() => { const p = getComputedStyle(document.querySelector('#part')), b = getComputedStyle(document.body); \
         return [p.backgroundColor, b.backgroundColor, p.color, b.color, p.overflowY]; })()",
    );
    assert_eq!((&look[0], &look[2]), (&look[1], &look[3]));
    assert_eq!(look[4], "auto");
    s.screenshot("full-screen-part");
    let _: bool = s.eval("(document.exitFullscreen(), true)");
    s.wait_until("document.fullscreenElement === null", 5000);
    let _: bool = s.eval(
        "(Element.prototype.requestFullscreen = () => Promise.reject(new TypeError('no')), true)",
    );
    s.click(&button);
    s.wait_until(&says(&at("full-screen", ".access-state"), "refused"), 3000);
    s.assert_clean();
}

#[test]
fn a_browser_without_a_full_screen_says_so_at_once() {
    let mut s = Session::new();
    s.add_init_script(
        "Object.defineProperty(Document.prototype, 'fullscreenEnabled', { value: false });",
    );
    s.open("/data/screen", EN);
    s.wait_until(
        &says(&at("full-screen", ".access-state"), "no full screen"),
        3000,
    );
    assert!(s.exists(&at("full-screen", ".btn:disabled")));
}

// ---- high legibility --------------------------------------------------------------------------

#[test]
fn the_legible_mode_grows_what_is_small_and_nothing_leaves_its_place() {
    let mut s = Session::new();
    for view in [View::small_phone(), View::phone(), View::desktop()] {
        s.open("/data/legible", view.lang("en"));
        // [smallest text, thinnest line] in px on the screen, of what the live widgets draw.
        let read = "(() => { const root = document.querySelector('[data-around]'); \
            const seen = [...root.querySelectorAll('*')].filter(e => !e.closest('.sr-only, .btn') && e.getClientRects().length && [...e.childNodes].some(n => n.nodeType === 3 && n.textContent.trim())); \
            const zoom = e => { let z = 1; for (; e; e = e.parentElement) z *= parseFloat(getComputedStyle(e).zoom) || 1; return z; }; \
            const text = Math.min(...seen.map(e => parseFloat(getComputedStyle(e).fontSize) * zoom(e))); \
            const line = Math.min(...[...root.querySelectorAll('.chart-path, .track-path')].map(e => parseFloat(getComputedStyle(e).strokeWidth) * zoom(e))); \
            return [text, line]; })()";
        let before: (f64, f64) = s.eval(read);
        let switch = at("legible", "input[role=switch]");
        s.focus(&switch);
        s.press(" ");
        s.wait_for("[data-around].legible", 3000);
        s.sleep_ms(300);
        let after: (f64, f64) = s.eval(read);
        assert!(
            after.0 >= 14.0 && after.0 > before.0,
            "{before:?} {after:?}"
        );
        assert!(after.1 >= 4.0 && after.1 > before.1, "{before:?} {after:?}");
        s.assert_no_overflow();
        let out: Vec<String> = s.eval(
            "[...document.querySelectorAll('[data-around] :is(.chart-grid text, .track-plot text, .live-label, .live-number, .live-state)')].filter(e => { \
              const r = e.getBoundingClientRect(), o = e.closest('.chart, .track, .readout, .gauge').getBoundingClientRect(); \
              return r.left < o.left - 1 || r.right > o.right + 1; }).map(e => e.textContent)",
        );
        assert!(out.is_empty(), "{out:?} at {}", view.width);
        s.screenshot(&format!("legible-on-{}", view.slug()));
    }
    s.assert_clean();
}

#[test]
fn the_choice_is_the_pages_and_stays() {
    let mut s = Session::new();
    s.open("/data/legible", EN);
    let root = "document.documentElement.classList.contains('legible')";
    let switch = at("legible-page", "input[role=switch]");
    s.focus(&switch);
    s.press(" ");
    s.wait_until(root, 3000);
    s.reload();
    s.wait_until(root, 5000);
    let on: bool = s.eval(&format!(
        "document.querySelector({}).checked",
        js_string(&switch)
    ));
    assert!(on);
    s.focus(&switch);
    s.press(" ");
    s.wait_until(&format!("!{root}"), 3000);
    assert!(s.eval::<bool>("localStorage.getItem('aba_legible') === null"));
}

#[test]
fn a_warning_and_a_caution_differ_without_a_colour() {
    let mut s = Session::new();
    s.open("/data/legible", EN);
    s.click(&at("legible", "label.toggle"));
    s.wait_for("[data-around].legible", 3000);
    let look: Vec<String> = s.eval(
        "['.readout:not(.caution, .warning)', '.readout.caution', '.readout.warning'].map(q => { const c = getComputedStyle(document.querySelector('[data-around] ' + q)); return [c.borderTopWidth, c.borderTopStyle, c.outlineStyle].join(' '); })",
    );
    assert!(
        look[0] != look[1] && look[1] != look[2] && look[0] != look[2],
        "{look:?}"
    );
    // Each says its state in a word as well.
    let words = s.count("[data-around] :is(.readout.caution, .readout.warning) .live-state");
    assert_eq!(words, 2);
}

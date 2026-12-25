//! "Override the Aba theme": one app with a theme of its own next to apps that share one
//! (docs/themes.md, section 4). Two apps are two ports of `127.0.0.1` (which share every cookie) or
//! two host names under the shared domain (which share only what names the domain).
//!
//! The boot script repeats the cookie rules of `aba_core::theme` in JavaScript: the first test runs
//! it for many addresses and compares every line it writes with the Rust functions.

use aba_browser_tests::{Session, View, js_string};
use aba_kit::theme::{
    Look, Palette, Scheme, StoredTheme, ThemeChoice, cookie_domain, own_cookie_header,
    own_cookie_name, set_cookie_headers,
};
use chromiumoxide::cdp::browser_protocol::emulation::SetScriptExecutionDisabledParams;
use serde::Deserialize;

const SWITCH: &str = "form.theme-picker [role='switch']";

/// What `<html>` shows in the first frame of every page opened after.
const FIRST_FRAME: &str = "requestAnimationFrame(() => { const r = document.documentElement; \
     window.__first = `${r.getAttribute('data-palette')} ${r.getAttribute('data-theme')}`; });";

/// The place of every control of the picker and of what follows it, on the page (not in the window).
const PLACES: &str = "(() => { const form = document.querySelector('form.theme-picker'); \
     const list = [...form.querySelectorAll('button, .theme-own-note')]; \
     let after = form; while (after && !after.nextElementSibling) after = after.parentElement; \
     if (after) list.push(after.nextElementSibling); \
     return list.map((e) => { const r = e.getBoundingClientRect(); \
       return [r.left + scrollX, r.top + scrollY, r.width, r.height].map((n) => Math.round(n * 10) / 10).join(' '); }); })()";

fn port(base: &str) -> &str {
    base.rsplit(':').next().expect("a port")
}

fn cookie(s: &Session, name: &str) -> Option<String> {
    s.cookies()
        .into_iter()
        .find(|(n, _)| n == name)
        .map(|(_, value)| value)
}

fn places(s: &Session) -> Vec<String> {
    s.eval(PLACES)
}

/// `palette theme` as `<html>` has them now.
fn shown(s: &Session) -> String {
    s.eval(
        "`${document.documentElement.getAttribute('data-palette')} ${document.documentElement.getAttribute('data-theme')}`",
    )
}

fn wait_shown(s: &Session, look: &str) {
    s.wait_until(
        &format!(
            "`${{document.documentElement.getAttribute('data-palette')}} ${{document.documentElement.getAttribute('data-theme')}}` === {}",
            js_string(look)
        ),
        10_000,
    );
}

fn checked(s: &Session) -> String {
    s.attr(SWITCH, "aria-checked").expect("the switch")
}

fn wait_checked(s: &Session, on: bool) {
    s.wait_until(
        &format!(
            "document.readyState === 'complete' && document.querySelector({})?.getAttribute('aria-checked') === '{on}'",
            js_string(SWITCH)
        ),
        10_000,
    );
}

fn note(s: &Session) -> String {
    s.text(".theme-own-note [role='status']")
}

fn pick(s: &Session, value: &str) {
    s.click(&format!("form.theme-picker button[value='{value}']"));
}

/// Opens the gallery's app (`provide_theme` and a picker) at `base`, with the look of its first frame.
fn open_app(s: &mut Session, base: &str, view: View) -> String {
    s.open_url(&format!("{base}/themes/app?lang=en"), view);
    s.wait_until(
        "document.documentElement.dataset.galleryReady === '1' && window.__first !== undefined",
        20_000,
    );
    s.eval("window.__first")
}

// ---- the script against the Rust rules ------------------------------------------------------

#[derive(Debug, Deserialize)]
struct Ran {
    /// The lines it assigned to `document.cookie`, per step.
    lines: Vec<Vec<String>>,
    /// `palette theme` on `<html>` after loading it and after each step.
    shown: Vec<String>,
    read: Option<serde_json::Value>,
    own: bool,
    own_name: String,
    domain: Option<String>,
}

/// Runs the boot script for `host` with `cookies` in its jar: a pick, the switch on, a pick, off.
const RUN: &str = r#"
const run = (host, secure, cookies) => {
  const jar = new Map(cookies.split('; ').filter(Boolean).map((c) => [c.slice(0, c.indexOf('=')), c.slice(c.indexOf('=') + 1)]));
  let lines = [];
  const attrs = new Map();
  const get = (n) => attrs.has(n) ? attrs.get(n) : null;
  const doc = {
    documentElement: { getAttribute: get, setAttribute: (n, v) => attrs.set(n, v), removeAttribute: (n) => attrs.delete(n) },
    currentScript: { dataset: { palette: 'ember' } },
    querySelectorAll: () => [],
    get cookie() { return [...jar].map(([k, v]) => k + '=' + v).join('; '); },
    set cookie(line) {
      lines.push(line);
      const pair = line.split('; ')[0];
      const name = pair.slice(0, pair.indexOf('='));
      if (line.includes('; Max-Age=0;')) jar.delete(name); else jar.set(name, pair.slice(name.length + 1));
    },
  };
  const hostname = host.replace(/:[0-9]*$/, '');
  const win = {};
  window.abaBootUnderTest(doc, { host, hostname, protocol: secure ? 'https:' : 'http:' }, win);
  const theme = win.abaTheme;
  const out = { lines: [], shown: [], read: theme.read(), own: theme.own(), own_name: theme.ownName(host), domain: theme.domain(hostname) };
  const step = (f) => { if (f) f(); out.lines.push(lines); lines = []; out.shown.push(get('data-palette') + ' ' + get('data-theme')); };
  step(null);
  step(() => theme.set({ palette: 'ocean' }));
  step(() => theme.setOwn(true));
  step(() => theme.set({ scheme: 'dark' }));
  step(() => theme.setOwn(false));
  return out;
};
"#;

fn load_boot_under_test(s: &mut Session) {
    s.open_raw("/maud");
    let ready: bool = s.eval(
        "new Promise((done) => { const t = document.createElement('script'); \
         t.src = '/__harness/boot-under-test.js'; t.onload = () => done(true); \
         t.onerror = () => done(false); document.head.append(t); })",
    );
    assert!(ready);
}

#[test]
fn the_boot_script_writes_what_the_rust_side_writes() {
    let mut s = Session::new();
    load_boot_under_test(&mut s);
    let default = Look::palette(Palette::Ember);
    for host in [
        "abaserver.net",
        "app.abaserver.net",
        "app.abaserver.net:8443",
        "127.0.0.1",
        "127.0.0.1:8329",
        "localhost:3000",
        "[::1]",
        "[::1]:8080",
        "box.example.net",
    ] {
        for secure in [false, true] {
            for shared in ["", "scheme=light", "scheme=light&palette=plum&density=1"] {
                let jar = if shared.is_empty() {
                    // Another app's own theme is not this one's.
                    "aba_theme_app_1=scheme=dark&palette=plum".to_string()
                } else {
                    format!("aba_theme={shared}; aba_theme_app_1=scheme=dark&palette=plum")
                };
                let ran: Ran = s.eval(&format!(
                    "(() => {{ {RUN} return run({}, {secure}, {}); }})()",
                    js_string(host),
                    js_string(&jar)
                ));
                let what = format!("{host} {secure} {jar}");
                let at_first = StoredTheme::from_cookies(&jar, host);
                assert!(!at_first.is_own() && !ran.own, "{what}");
                assert_eq!(ran.read.is_some(), at_first.choice().is_some(), "{what}");
                assert_eq!(ran.own_name, own_cookie_name(host), "{what}");
                assert_eq!(ran.domain.as_deref(), cookie_domain(host), "{what}");

                let start = at_first.choice().unwrap_or_default();
                let picked = start.with_palette(Palette::Ocean);
                let own = picked.look(default);
                let own_dark = Look::new(Scheme::Dark, own.palette);
                let on_page = |look: Look| {
                    let theme = look.scheme.attribute().unwrap_or("null");
                    format!("{} {theme}", look.palette.name())
                };
                assert_eq!(
                    ran.lines,
                    [
                        vec![],
                        set_cookie_headers(picked, host, secure),
                        vec![own_cookie_header(Some(own), host, secure)],
                        vec![own_cookie_header(Some(own_dark), host, secure)],
                        vec![own_cookie_header(None, host, secure)],
                    ],
                    "{what}"
                );
                assert_eq!(
                    ran.shown,
                    [start.look(default), own, own, own_dark, own].map(on_page),
                    "{what}"
                );
            }
        }
    }
    // The names of odd addresses, which no page has; both sides say the same.
    s.open_page("/pwa-demo", View::phone());
    for host in [
        "",
        ":",
        ":8329",
        "::1",
        "::1:8080",
        "127.0.0.1:",
        "127.0.0.1:0",
        "127.0.0.1:80",
        "app.abaserver.net:443",
        "[::1]:443",
        "127.0.0.1:65535",
        "127.0.0.1:65536",
        "127.0.0.1:99999999999999999999",
        "127.0.0.1:+80",
        "127.0.0.1:-1",
        "127.0.0.1:80a",
        "127.0.0.1:8329; x=1",
        "127.0.0.1:08329",
        " 127.0.0.1:8329 ",
        "[::1:8080",
        "::1]:8080",
        "[::1]x:8080",
        "[fe80::1%25eth0]:8080",
    ] {
        let name: String = s.eval(&format!("window.abaTheme.ownName({})", js_string(host)));
        assert_eq!(name, own_cookie_name(host), "{host:?}");
    }
    // What it reads: an own theme leniently, as Rust does.
    load_boot_under_test(&mut s);
    for own in [
        "scheme=dark&palette=plum",
        "scheme=dark&palette=neon",
        "scheme=neon",
        "",
        "palette=ocean&scheme=light&density=compact",
    ] {
        let jar = format!("aba_theme=palette=contrast; aba_theme_app={own}");
        let ran: Ran = s.eval(&format!(
            "(() => {{ {RUN} return run('app.abaserver.net', true, {}); }})()",
            js_string(&jar)
        ));
        let stored = StoredTheme::from_cookies(&jar, "app.abaserver.net");
        assert_eq!(ran.own, stored.is_own(), "{jar}");
        let look = stored.choice().unwrap().look(default);
        let theme = look.scheme.attribute().unwrap_or("null");
        assert_eq!(
            ran.shown[0],
            format!("{} {theme}", look.palette.name()),
            "{jar}"
        );
    }
}

// ---- two apps in one browser ----------------------------------------------------------------

/// One app gets its own theme, the other one and the shared pick go on without it.
fn one_app_leaves_the_shared_theme(s: &mut Session, here: &str, there: &str, view: View) {
    let own_name = own_cookie_name(here.trim_start_matches("http://"));
    open_app(s, here, view);
    pick(s, "ocean");
    pick(s, "light");
    wait_shown(s, "ocean light");
    assert_eq!(
        cookie(s, "aba_theme").as_deref(),
        Some("scheme=light&palette=ocean")
    );
    assert_eq!(
        open_app(s, there, view),
        "ocean light",
        "one pick, every app"
    );

    // On: nothing changes on the screen, the focus stays, the line says what a pick changes.
    open_app(s, here, view);
    assert_eq!(
        (checked(s).as_str(), note(s).as_str()),
        ("false", "All Aba apps share this theme.")
    );
    let before = places(s);
    s.click(SWITCH);
    wait_checked(s, true);
    assert_eq!(shown(s), "ocean light");
    assert_eq!(places(s), before, "the switch on moves nothing");
    assert!(s.eval::<bool>(&format!(
        "document.activeElement === document.querySelector({})",
        js_string(SWITCH)
    )));
    assert_eq!(note(s), "Only this app. The others keep the Aba theme.");
    assert_eq!(
        cookie(s, &own_name).as_deref(),
        Some("scheme=light&palette=ocean")
    );

    // A pick here is for this app only.
    pick(s, "plum");
    pick(s, "dark");
    wait_shown(s, "plum dark");
    assert_eq!(
        cookie(s, &own_name).as_deref(),
        Some("scheme=dark&palette=plum")
    );
    assert_eq!(
        cookie(s, "aba_theme").as_deref(),
        Some("scheme=light&palette=ocean")
    );

    // The other app: the shared look, its switch off; its pick is for the others.
    assert_eq!(open_app(s, there, view), "ocean light");
    assert_eq!(checked(s), "false");
    pick(s, "ember");
    wait_shown(s, "ember light");
    assert_eq!(
        cookie(s, "aba_theme").as_deref(),
        Some("scheme=light&palette=ember")
    );

    // Back here: the own look from the first frame on, also after a reload.
    assert_eq!(open_app(s, here, view), "plum dark");
    s.reload();
    s.wait_until(
        "document.documentElement.dataset.galleryReady === '1' && window.__first !== undefined",
        20_000,
    );
    assert_eq!(s.eval::<String>("window.__first"), "plum dark");
    wait_checked(s, true);
    wait_shown(s, "plum dark");

    // Off: the shared one at once, the pick of the other app included.
    let before = places(s);
    s.click(SWITCH);
    wait_shown(s, "ember light");
    wait_checked(s, false);
    assert_eq!(places(s), before, "the switch off moves nothing");
    assert_eq!(note(s), "All Aba apps share this theme.");
    assert_eq!(cookie(s, &own_name), None);
    assert_eq!(
        cookie(s, "aba_theme").as_deref(),
        Some("scheme=light&palette=ember")
    );
    // Two names of a host over http: Chrome tells that it ignores the header there.
    s.assert_clean_except(&["The Cross-Origin-Opener-Policy header has been ignored"]);
}

#[test]
fn two_ports_share_one_theme_until_one_app_overrides_it() {
    let mut s = Session::new();
    s.add_init_script(FIRST_FRAME);
    let (here, there) = (s.url(""), s.second_app());
    assert_ne!(port(&here), port(&there));
    one_app_leaves_the_shared_theme(&mut s, &here, &there, View::phone().lang("en"));
}

#[test]
fn two_host_names_share_one_theme_until_one_app_overrides_it() {
    let mut s = Session::new();
    s.add_init_script(FIRST_FRAME);
    let base = s.url("");
    let port = port(&base);
    let (here, there) = (
        format!("http://one.abaserver.net:{port}"),
        format!("http://two.abaserver.net:{port}"),
    );
    one_app_leaves_the_shared_theme(&mut s, &here, &there, View::desktop().lang("en"));
}

/// The window gets the focus again after another app (or another tab) changed a cookie.
#[test]
fn the_focus_brings_the_shared_pick_only_to_an_app_that_shares_it() {
    let mut s = Session::new();
    s.add_init_script(FIRST_FRAME);
    let base = s.url("");
    let own = own_cookie_name(base.trim_start_matches("http://"));
    open_app(&mut s, &base, View::phone());
    let elsewhere = |s: &Session, line: &str| {
        let _: bool = s.eval(&format!(
            "(document.cookie = {}, window.dispatchEvent(new Event('focus')), true)",
            js_string(line)
        ));
    };
    elsewhere(&s, "aba_theme=scheme=dark&palette=ocean; Path=/");
    wait_shown(&s, "ocean dark");
    s.click(SWITCH);
    wait_checked(&s, true);
    elsewhere(&s, "aba_theme=scheme=light&palette=ember; Path=/");
    s.sleep_ms(300);
    assert_eq!(shown(&s), "ocean dark", "an own theme does not follow");
    // Another tab of this app picks, and then presses the switch off.
    elsewhere(&s, &format!("{own}=scheme=dark&palette=plum; Path=/"));
    wait_shown(&s, "plum dark");
    elsewhere(&s, &format!("{own}=; Max-Age=0; Path=/"));
    wait_shown(&s, "ember light");
    wait_checked(&s, false);
    // And on again, without a focus in between: a pick here still belongs to this app.
    let _: bool = s.eval(&format!(
        "(document.cookie = {}, true)",
        js_string(&format!("{own}=scheme=dark&palette=aba; Path=/"))
    ));
    pick(&s, "contrast");
    wait_shown(&s, "contrast dark");
    assert_eq!(
        cookie(&s, &own).as_deref(),
        Some("scheme=dark&palette=contrast")
    );
    assert_eq!(
        cookie(&s, "aba_theme").as_deref(),
        Some("scheme=light&palette=ember")
    );
    s.assert_clean();
}

// ---- without a script -----------------------------------------------------------------------

/// A server page without JavaScript: the same steps by form posts.
#[test]
fn the_maud_picker_does_it_without_a_script() {
    let mut s = Session::new();
    s.block_on(
        s.page()
            .execute(SetScriptExecutionDisabledParams::new(true)),
    )
    .expect("no scripts");
    let (here, there) = (s.url(""), s.second_app());
    let own_name = own_cookie_name(here.trim_start_matches("http://"));
    let page = "/maud/flows-settings?lang=en";
    let view = View::phone();
    s.open_url(&format!("{here}{page}"), view);
    // (A swatch of the fixed tab bar's height is under it: the harness scrolls it free.)
    pick(&s, "ocean");
    wait_shown(&s, "ocean null");
    pick(&s, "light");
    wait_shown(&s, "ocean light");

    // On by keyboard: the page comes back at the switch, with the focus on it, and as it was.
    let before = places(&s);
    s.focus(SWITCH);
    s.press(" ");
    wait_checked(&s, true);
    assert_eq!(shown(&s), "ocean light");
    assert_eq!(places(&s), before);
    assert_eq!(
        s.eval::<String>("location.pathname + location.search"),
        page
    );
    s.wait_until("document.activeElement?.id === 'theme-own'", 5_000);
    let in_view: bool = s.eval(&format!(
        "(() => {{ const r = document.querySelector({}).getBoundingClientRect(); \
         return r.top >= 0 && r.bottom <= innerHeight; }})()",
        js_string(SWITCH)
    ));
    assert!(in_view);
    assert_eq!(note(&s), "Only this app. The others keep the Aba theme.");

    pick(&s, "dark");
    wait_shown(&s, "ocean dark");
    pick(&s, "plum");
    wait_shown(&s, "plum dark");
    assert_eq!(
        cookie(&s, &own_name).as_deref(),
        Some("scheme=dark&palette=plum")
    );
    assert_eq!(
        cookie(&s, "aba_theme").as_deref(),
        Some("scheme=light&palette=ocean")
    );

    // The next port, and its theme page.
    s.open_url(&format!("{there}{page}"), view);
    assert_eq!(
        (shown(&s).as_str(), checked(&s).as_str()),
        ("ocean light", "false")
    );
    s.open_url(&format!("{there}/aba/theme?lang=en"), view);
    pick(&s, "ember");
    wait_shown(&s, "ember light");

    // The theme page of the first app, and off there.
    s.open_url(&format!("{here}/aba/theme?lang=en"), view);
    assert_eq!(
        (shown(&s).as_str(), checked(&s).as_str()),
        ("plum dark", "true")
    );
    s.click(SWITCH);
    wait_checked(&s, false);
    assert_eq!(shown(&s), "ember light");
    assert_eq!(cookie(&s, &own_name), None);
    s.assert_clean();
}

// ---- focus and scroll -----------------------------------------------------------------------

/// The room that brings the switch to the middle counts for the return to `#theme-own` alone: the
/// keyboard's focus on a switch that is in full view scrolls nothing, on a server page and on a
/// Leptos one, high and low in the window.
#[test]
fn a_tab_to_the_switch_scrolls_nothing() {
    let mut s = Session::new();
    for page in ["/maud/flows-settings", "/themes/app"] {
        s.open_page(page, View::phone().lang("en"));
        s.wait_until(
            &format!(
                "(location.pathname.startsWith('/maud') || document.documentElement.dataset.galleryReady === '1') \
                 && document.querySelector({}) !== null",
                js_string(SWITCH)
            ),
            20_000,
        );
        // Room above and below, so the window can have the switch anywhere.
        let _: bool = s.eval("(document.body.style.paddingBlock = '100vh', true)");
        for at in [0.2, 0.7] {
            // The last swatch takes the focus without a scroll, then the switch is put there.
            let (start, top): (f64, f64) = s.eval(&format!(
                "(() => {{ document.querySelector(\"form.theme-picker button.swatch[value='contrast']\") \
                 .focus({{ preventScroll: true }}); const e = document.querySelector({}); \
                 scrollTo(0, e.getBoundingClientRect().top + scrollY - innerHeight * {at}); \
                 return [scrollY, e.getBoundingClientRect().top / innerHeight]; }})()",
                js_string(SWITCH)
            ));
            assert!(
                (top - at).abs() < 0.01,
                "{page}: the switch at {top}, not {at}"
            );
            s.press("Tab");
            assert_eq!(s.focused().text, "Override the Aba theme");
            let end: f64 = s.eval(
                "new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => done(scrollY))))",
            );
            assert_eq!(end, start, "{page}: the switch at {at} of the window");
        }
        // The server page's return (without a script) still lands with the switch mid-window.
        if page.starts_with("/maud") {
            let top: f64 = s.eval(&format!(
                "new Promise((done) => {{ scrollTo(0, 0); location.hash = 'theme-own'; \
                 requestAnimationFrame(() => requestAnimationFrame(() => \
                 done(document.querySelector({}).getBoundingClientRect().top / innerHeight))); }})",
                js_string(SWITCH)
            ));
            assert!((0.4..=0.55).contains(&top), "{top}");
        }
    }
    s.assert_clean();
}

// ---- offline, and the script's own switch ---------------------------------------------------

/// A page with the boot script (its own `window.abaTheme`), and the worker's offline page.
#[test]
fn the_boot_scripts_switch_and_the_offline_page() {
    let mut s = Session::new();
    s.add_init_script(FIRST_FRAME);
    s.open_page("/pwa-demo", View::phone());
    s.wait_until("navigator.serviceWorker.controller !== null", 20_000);
    let said: Vec<bool> = s.eval(
        "[abaTheme.set({ scheme: 'light', palette: 'ocean' }), abaTheme.own(), abaTheme.setOwn(true), \
          abaTheme.own(), abaTheme.set({ scheme: 'dark', palette: 'plum' })]",
    );
    assert_eq!(said, [true, false, true, true, true]);
    assert_eq!(shown(&s), "plum dark");
    assert_eq!(
        cookie(&s, "aba_theme").as_deref(),
        Some("scheme=light&palette=ocean")
    );
    let _: String = s.eval("fetch('/pwa-demo/down').then((r) => r.text())");
    s.reload();
    assert_eq!(s.text("h1"), "Offline");
    s.wait_until("window.__first !== undefined", 5_000);
    assert_eq!(s.eval::<String>("window.__first"), "plum dark");
    let _: String = s.eval("fetch('/pwa-demo/up').then((r) => r.text())");
    let off: bool = s.eval("abaTheme.setOwn(false)");
    assert!(off);
    assert_eq!(shown(&s), "ocean light");
}

// ---- keyboard, screen reader, sizes ---------------------------------------------------------

#[test]
fn the_switch_is_a_switch_for_the_keyboard_and_a_screen_reader() {
    let mut s = Session::new();
    s.add_init_script(FIRST_FRAME);
    let base = s.url("");
    open_app(&mut s, &base, View::phone());
    s.focus("form.theme-picker button.swatch[value='contrast']");
    s.press("Tab");
    let node = s.ax_of(SWITCH);
    assert_eq!(
        (
            node.role.as_str(),
            node.name.as_str(),
            node.prop("checked").as_str()
        ),
        ("switch", "Override the Aba theme", "false")
    );
    for (key, on) in [(" ", true), ("Enter", false), ("Enter", true)] {
        s.press(key);
        wait_checked(&s, on);
        assert_eq!(s.ax_of(SWITCH).prop("checked"), on.to_string());
        assert_eq!(s.focused().text, "Override the Aba theme");
    }
    // The line is a live region that stays and changes its text; the text that keeps the room is
    // for nobody.
    assert_eq!(s.count(".theme-own-note > [role='status']"), 1);
    let described: String = s.eval(&format!(
        "document.getElementById(document.querySelector({}).getAttribute('aria-describedby')).textContent",
        js_string(SWITCH)
    ));
    assert_eq!(described, "Only this app. The others keep the Aba theme.");
    assert_eq!(
        s.attr(".theme-own-room", "aria-hidden").as_deref(),
        Some("true")
    );
    s.assert_clean();
}

/// Every width, scheme and language: the switch is big enough, and nothing moves, also when the
/// look that comes back differs in both parts.
#[test]
fn the_switch_moves_nothing_at_any_width() {
    for lang in ["de", "en"] {
        let mut s = Session::new();
        for view in View::all() {
            let view = view.lang(lang);
            s.open_page("/maud/theme", view);
            let _: bool = s.eval(
                "(document.cookie = 'aba_theme=scheme=light&palette=contrast; Path=/', \
                  document.cookie = `aba_theme_app_${location.port}=; Max-Age=0; Path=/`, true)",
            );
            s.open("/themes/picker", view);
            // The live picker of the page, which follows the cookies.
            let live = "[data-state='live'] ";
            let places = |s: &Session| -> Vec<String> {
                s.eval(&PLACES.replace(
                    "'form.theme-picker'",
                    "\"[data-state='live'] form.theme-picker\"",
                ))
            };
            let switch = format!("{live}[role='switch']");
            let start = places(&s);
            let height: f64 = s.eval(&format!(
                "document.querySelector({}).getBoundingClientRect().height",
                js_string(&switch)
            ));
            assert!(height >= 44.0, "{height}");
            for (press, want) in [
                (switch.as_str(), "true"),
                ("[data-state='live'] button[value='plum']", "true"),
                ("[data-state='live'] button[value='dark']", "true"),
                (switch.as_str(), "false"),
            ] {
                s.click(press);
                s.wait_until(
                    &format!(
                        "document.querySelector({}).getAttribute('aria-checked') === '{want}'",
                        js_string(&switch)
                    ),
                    5_000,
                );
                assert_eq!(places(&s), start, "{press} at {} {lang}", view.slug());
            }
            s.assert_no_overflow();
            s.assert_clean();
        }
    }
}

/// The settings section with the switch off and on, for looking at.
#[test]
fn the_settings_section_for_a_look() {
    let mut s = Session::new();
    for (view, look, own) in [
        (
            View::phone().light(),
            ThemeChoice::new(Scheme::Light, Palette::Aba),
            false,
        ),
        (
            View::phone().dark(),
            ThemeChoice::new(Scheme::Dark, Palette::Plum),
            true,
        ),
        (
            View::desktop().dark(),
            ThemeChoice::new(Scheme::Dark, Palette::Aba),
            false,
        ),
        (
            View::desktop().light(),
            ThemeChoice::new(Scheme::Light, Palette::Plum),
            true,
        ),
    ] {
        s.open_raw("/maud");
        let name = if own {
            "aba_theme_app_${location.port}"
        } else {
            "aba_theme"
        };
        let _: bool = s.eval(&format!(
            "(document.cookie = `aba_theme_app_${{location.port}}=; Max-Age=0; Path=/`, \
              document.cookie = `{name}={}; Path=/`, true)",
            look.cookie_value()
        ));
        s.open_url(&s.url("/maud/flows-settings?lang=en"), view);
        assert_eq!(checked(&s), own.to_string());
        s.assert_no_overflow();
        s.assert_clean();
        s.screenshot(&format!(
            "settings-{}-{}-{}",
            view.slug(),
            look.scheme.map_or("", Scheme::as_str),
            if own { "on" } else { "off" }
        ));
    }
}

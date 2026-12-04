//! Owner: W5 (themes). Browser tests of the theme: the gallery's theme pages at every width, the
//! picker switching palette and scheme in place (attributes, computed colours, the cookie,
//! keyboard, the accessibility tree), the choice surviving a reload and showing before the first
//! paint (aba-boot.js in the gallery, the server's attributes on a maud page and on aba-kit's
//! theme page), the form without a script (`POST /aba/theme`), the move from the 0.3
//! `localStorage` key, every palette times scheme measured for contrast as the browser draws it,
//! and forced colours.
//!
//! Run: see docs/conventions.md, "Browser tests" (one Chrome per `Session`, at most
//! `ABA_BROWSERS` at once).

use aba_browser_tests::{Session, View, js_string};
use aba_kit::theme::Palette;
use aba_kit::theme::contrast::{Rgb, ratio};
use aba_kit::theme::tokens::{self, Tokens};
use chromiumoxide::cdp::browser_protocol::page::AddScriptToEvaluateOnNewDocumentParams;
use serde::Deserialize;

/// Every palette times scheme, as the gallery's palettes page names its states.
const PREVIEWS: [(&str, Palette, bool); 10] = [
    ("aba-light", Palette::Aba, false),
    ("aba-dark", Palette::Aba, true),
    ("ember-light", Palette::Ember, false),
    ("ember-dark", Palette::Ember, true),
    ("ocean-light", Palette::Ocean, false),
    ("ocean-dark", Palette::Ocean, true),
    ("plum-light", Palette::Plum, false),
    ("plum-dark", Palette::Plum, true),
    ("contrast-light", Palette::Contrast, false),
    ("contrast-dark", Palette::Contrast, true),
];

/// Records, before any script of a page runs, what `<html>` shows in the first frame (before
/// the first paint) and every later change of its `data-theme` and `data-palette`.
const FIRST_FRAME_PROBE: &str = r#"
window.__abaChanges = [];
window.__abaFirstFrame = null;
new MutationObserver((list) => {
  for (const m of list) {
    if (m.target !== document.documentElement) continue;
    window.__abaChanges.push({
      name: m.attributeName,
      value: m.target.getAttribute(m.attributeName),
      painted: window.__abaFirstFrame !== null,
    });
  }
}).observe(document, { subtree: true, attributes: true, attributeFilter: ["data-theme", "data-palette"] });
requestAnimationFrame(() => {
  const root = document.documentElement;
  window.__abaFirstFrame = {
    theme: root.getAttribute("data-theme"),
    palette: root.getAttribute("data-palette"),
    bg: getComputedStyle(root).getPropertyValue("--bg").trim(),
  };
});
"#;

#[derive(Debug, Deserialize, PartialEq)]
struct FirstFrame {
    theme: Option<String>,
    palette: Option<String>,
    bg: String,
}

#[derive(Debug, Deserialize)]
struct Change {
    name: String,
    value: Option<String>,
    painted: bool,
}

fn install_first_frame_probe(s: &Session) {
    s.block_on(
        s.page()
            .execute(AddScriptToEvaluateOnNewDocumentParams::new(
                FIRST_FRAME_PROBE,
            )),
    )
    .expect("the first-frame probe");
}

/// What `<html>` showed in the first frame.
fn first_frame(s: &Session) -> FirstFrame {
    s.wait_until("window.__abaFirstFrame !== null", 10_000);
    s.eval("window.__abaFirstFrame")
}

/// The changes of `data-theme` and `data-palette` after the first paint.
fn changes_after_paint(s: &Session) -> Vec<String> {
    let changes: Vec<Change> = s.eval("window.__abaChanges");
    changes
        .into_iter()
        .filter(|c| c.painted)
        .map(|c| format!("{}={:?}", c.name, c.value))
        .collect()
}

fn html_attr(s: &Session, name: &str) -> Option<String> {
    s.attr("html", name)
}

/// The `aba_theme` cookie the browser holds for the page.
fn theme_cookie(s: &Session) -> Option<String> {
    s.cookies()
        .into_iter()
        .find(|(name, _)| name == "aba_theme")
        .map(|(_, value)| value)
}

/// A computed colour of the first element matching `selector` (`color`, `background-color`,
/// ...).
fn colour(s: &Session, selector: &str, property: &str) -> Rgb {
    let text: String = s.eval(&format!(
        "getComputedStyle(document.querySelector({})).getPropertyValue({})",
        js_string(selector),
        js_string(property)
    ));
    Rgb::parse_css_rgb(&text).unwrap_or_else(|| panic!("{selector} {property}: {text}"))
}

fn hex(value: &str) -> Rgb {
    Rgb::parse_hex(value).unwrap_or_else(|| panic!("no colour: {value}"))
}

/// What a system colour (`Highlight`, `HighlightText`) is in this browser now.
fn system_colour(s: &Session, name: &str) -> Rgb {
    let text: String = s.eval(&format!(
        "(() => {{ const e = document.createElement('span'); e.style.backgroundColor = {}; \
         document.body.append(e); const c = getComputedStyle(e).backgroundColor; e.remove(); return c; }})()",
        js_string(name)
    ));
    Rgb::parse_css_rgb(&text).unwrap_or_else(|| panic!("{name}: {text}"))
}

/// Opens a gallery page by its path alone (no query) and waits until the gallery is ready.
fn open_gallery_raw(s: &mut Session, path: &str) {
    s.open_raw(path);
    s.wait_until(
        "document.documentElement.dataset.galleryReady === '1'",
        20_000,
    );
}

#[test]
fn every_theme_page_is_clean_at_every_width() {
    let mut s = Session::new();
    for page in [
        "/themes/palettes",
        "/themes/picker",
        "/themes/app",
        "/themes/forced-colors",
    ] {
        s.check_page(page);
    }
    // In English too, and in each palette (the gallery's switch).
    for palette in ["ember", "ocean", "plum", "contrast"] {
        s.open(
            "/themes/picker",
            View::phone().dark().palette(palette).lang("en"),
        );
        s.assert_clean();
        s.assert_no_overflow();
        s.screenshot(&format!("picker-390-dark-{palette}-en"));
    }
}

#[test]
fn the_picker_switches_palette_and_scheme_in_place() {
    let mut s = Session::new();
    s.open("/themes/picker", View::desktop().light().lang("en"));
    s.assert_clean();
    let live = "[data-state='live']";
    assert_eq!(html_attr(&s, "data-palette").as_deref(), Some("aba"));
    assert_eq!(html_attr(&s, "data-theme").as_deref(), Some("light"));
    assert_eq!(theme_cookie(&s), None);
    // Names and states as a screen reader gets them.
    s.assert_ax("group", "Scheme");
    s.assert_ax("group", "Colours");
    let aba = s.ax_of(&format!("{live} button.swatch[value='aba']"));
    assert_eq!((aba.role.as_str(), aba.name.as_str()), ("button", "Green"));
    assert_eq!(aba.prop("pressed"), "true");

    // A palette: <html>, the computed colours, the cookie; the focus stays on the swatch.
    s.click(&format!("{live} button.swatch[value='ocean']"));
    s.wait_until(
        "document.documentElement.getAttribute('data-palette') === 'ocean'",
        5_000,
    );
    assert_eq!(
        colour(&s, "body", "background-color"),
        hex(tokens::OCEAN_LIGHT.bg)
    );
    assert_eq!(colour(&s, "body", "color"), hex(tokens::OCEAN_LIGHT.text));
    let primary: String =
        s.eval("getComputedStyle(document.documentElement).getPropertyValue('--primary').trim()");
    assert_eq!(primary, tokens::OCEAN_LIGHT.primary);
    assert_eq!(theme_cookie(&s).as_deref(), Some("palette=ocean"));
    assert_eq!(
        s.attr(
            &format!("{live} button.swatch[value='ocean']"),
            "aria-pressed"
        )
        .as_deref(),
        Some("true")
    );
    assert_eq!(
        s.attr(
            &format!("{live} button.swatch[value='aba']"),
            "aria-pressed"
        )
        .as_deref(),
        Some("false")
    );
    let focused = s.focused();
    assert_eq!(
        (focused.tag.as_str(), focused.text.as_str()),
        ("button", "Ocean")
    );
    // No navigation happened: the form's submit stayed in place.
    let path: String = s.eval("location.pathname");
    assert_eq!(path, "/themes/picker");

    // A scheme by keyboard: Enter on the focused button.
    s.focus(&format!("{live} button[value='dark']"));
    s.press("Enter");
    s.wait_until(
        "document.documentElement.getAttribute('data-theme') === 'dark'",
        5_000,
    );
    assert_eq!(
        colour(&s, "body", "background-color"),
        hex(tokens::OCEAN_DARK.bg)
    );
    assert_eq!(
        theme_cookie(&s).as_deref(),
        Some("scheme=dark&palette=ocean")
    );
    assert_eq!(
        s.ax_of(&format!("{live} button[value='dark']"))
            .prop("pressed"),
        "true"
    );

    // Space on a swatch; Tab moves on to the next one.
    s.focus(&format!("{live} button.swatch[value='plum']"));
    s.press(" ");
    s.wait_until(
        "document.documentElement.getAttribute('data-palette') === 'plum'",
        5_000,
    );
    assert_eq!(
        colour(&s, "body", "background-color"),
        hex(tokens::PLUM_DARK.bg)
    );
    assert_eq!(
        s.attr(&format!("{live} [data-look]"), "data-look")
            .as_deref(),
        Some("plum-dark")
    );
    s.press("Tab");
    assert_eq!(s.focused().text, "High contrast");

    // The system's scheme removes data-theme; the emulated system is light in this view.
    s.focus(&format!("{live} button[value='system']"));
    s.press("Enter");
    s.wait_until(
        "!document.documentElement.hasAttribute('data-theme')",
        5_000,
    );
    assert_eq!(
        theme_cookie(&s).as_deref(),
        Some("scheme=system&palette=plum")
    );
    assert_eq!(
        colour(&s, "body", "background-color"),
        hex(tokens::PLUM_LIGHT.bg)
    );
    s.screenshot("picker-after-picks");
    s.assert_clean();
}

#[test]
fn the_choice_survives_a_reload_and_shows_before_the_first_paint() {
    let mut s = Session::new();
    install_first_frame_probe(&s);
    s.open("/themes/picker", View::desktop().light().lang("en"));
    s.click("[data-state='live'] button.swatch[value='contrast']");
    s.click("[data-state='live'] button[value='dark']");
    s.wait_until(
        "document.documentElement.getAttribute('data-theme') === 'dark'",
        5_000,
    );
    assert_eq!(
        theme_cookie(&s).as_deref(),
        Some("scheme=dark&palette=contrast")
    );
    let expected = FirstFrame {
        theme: Some("dark".into()),
        palette: Some("contrast".into()),
        bg: tokens::CONTRAST_DARK.bg.into(),
    };

    // An app (the gallery's bare page, no query): aba-boot.js puts the cookie's look on
    // <html> before the first paint, the app's theme state keeps it.
    open_gallery_raw(&mut s, "/themes/app");
    assert_eq!(first_frame(&s), expected);
    s.wait_until(
        "document.querySelector(\"[data-state='now'] [data-look]\").dataset.look === 'contrast-dark'",
        5_000,
    );
    assert_eq!(html_attr(&s, "data-palette").as_deref(), Some("contrast"));
    assert_eq!(html_attr(&s, "data-theme").as_deref(), Some("dark"));
    assert_eq!(
        colour(&s, "body", "background-color"),
        hex(tokens::CONTRAST_DARK.bg)
    );
    assert_eq!(
        s.attr(
            "[data-state='picker'] button.swatch[value='contrast']",
            "aria-pressed"
        )
        .as_deref(),
        Some("true")
    );
    s.assert_clean();
    s.screenshot("app-contrast-dark");

    // A reload: the same look from the first frame on.
    s.reload();
    s.wait_until(
        "document.documentElement.dataset.galleryReady === '1'",
        20_000,
    );
    assert_eq!(first_frame(&s), expected);
    s.wait_until(
        "document.querySelector(\"[data-state='now'] [data-look]\").dataset.look === 'contrast-dark'",
        5_000,
    );
    assert_eq!(html_attr(&s, "data-theme").as_deref(), Some("dark"));
    s.assert_clean();

    // A maud page (the maud gallery renders with Shell::page_themed, the cookie's look written by
    // the server): the look before the first paint and no change after it.
    s.open_raw("/maud?lang=en");
    assert_eq!(first_frame(&s), expected);
    assert_eq!(changes_after_paint(&s), Vec::<String>::new());
    assert_eq!(
        colour(&s, "body", "background-color"),
        hex(tokens::CONTRAST_DARK.bg)
    );
    s.assert_clean();

    // aba-kit's theme page: the server writes the look onto <html>, no script at all.
    s.open_raw("/aba/theme?lang=en&back=/maud");
    let scripts: usize = s.count("script");
    assert_eq!(scripts, 0);
    assert_eq!(first_frame(&s), expected);
    assert_eq!(changes_after_paint(&s), Vec::<String>::new());
    let changes: Vec<Change> = s.eval("window.__abaChanges");
    assert!(changes.is_empty(), "{changes:?}");
    s.assert_clean();
}

#[test]
fn the_form_works_without_a_script() {
    let mut s = Session::new();
    install_first_frame_probe(&s);
    let page = "/aba/theme?lang=en&back=%2Fmaud";
    s.open_raw(page);
    assert_eq!(html_attr(&s, "data-palette").as_deref(), Some("aba"));
    assert_eq!(html_attr(&s, "data-theme"), None);
    assert_eq!(theme_cookie(&s), None);
    s.assert_ax("heading", "Theme");
    s.assert_clean();
    s.screenshot("theme-page-start");

    // Each button posts (the CSRF guard lets the page's own form through), the server stores
    // the cookie and answers 303 back to the page, which it renders in the new look.
    s.click("form.theme-picker button[value='plum']");
    s.wait_until(
        "document.readyState === 'complete' && document.documentElement.getAttribute('data-palette') === 'plum'",
        10_000,
    );
    assert_eq!(theme_cookie(&s).as_deref(), Some("palette=plum"));
    assert_eq!(
        s.attr("button.swatch[value='plum']", "aria-pressed")
            .as_deref(),
        Some("true")
    );
    assert_eq!(first_frame(&s).palette.as_deref(), Some("plum"));
    s.click("form.theme-picker button[value='dark']");
    s.wait_until(
        "document.readyState === 'complete' && document.documentElement.getAttribute('data-theme') === 'dark'",
        10_000,
    );
    assert_eq!(
        theme_cookie(&s).as_deref(),
        Some("scheme=dark&palette=plum")
    );
    assert_eq!(
        colour(&s, "body", "background-color"),
        hex(tokens::PLUM_DARK.bg)
    );
    // The picker came back to the theme page itself.
    let path: String = s.eval("location.pathname + location.search");
    assert_eq!(path, page);
    s.assert_clean();
    s.screenshot("theme-page-plum-dark");

    // Its link goes back to the page it was opened from, which shows the choice from the first
    // frame on.
    s.click("a.btn[href='/maud']");
    s.wait_until(
        "location.pathname === '/maud' && document.readyState === 'complete'",
        10_000,
    );
    let shown = first_frame(&s);
    assert_eq!(
        (shown.theme.as_deref(), shown.palette.as_deref()),
        (Some("dark"), Some("plum"))
    );
    s.assert_clean();

    // A foreign way back goes to the start page, not to the other site.
    let status: u16 = s.eval(
        "(async () => (await fetch('/aba/theme', { method: 'POST', redirect: 'manual', \
         headers: { 'content-type': 'application/x-www-form-urlencoded' }, \
         body: 'back=https%3A%2F%2Fevil.example%2F&scheme=light' })).status)()",
    );
    // A manual redirect is an opaque answer to a script (status 0); the cookie is set anyway.
    assert_eq!(status, 0);
    assert_eq!(
        theme_cookie(&s).as_deref(),
        Some("scheme=light&palette=plum")
    );
    let location: String = s.eval(
        "(async () => { const r = await fetch('/aba/theme', { method: 'POST', \
         headers: { 'content-type': 'application/x-www-form-urlencoded' }, \
         body: 'back=%2F%2Fevil.example%2F&scheme=dark' }); return new URL(r.url).host === location.host ? new URL(r.url).pathname : r.url; })()",
    );
    assert_eq!(location, "/");
}

#[test]
fn the_03_key_moves_into_the_cookie_once() {
    let mut s = Session::new();
    // The gallery's app moves its 0.3 key ("gallery.theme") when no cookie exists.
    s.open_raw("/maud");
    let _ = s.eval_json("localStorage.setItem('gallery.theme', 'dark')");
    open_gallery_raw(&mut s, "/themes/app");
    s.wait_until(
        "document.documentElement.getAttribute('data-theme') === 'dark'",
        5_000,
    );
    assert_eq!(theme_cookie(&s).as_deref(), Some("scheme=dark"));
    let left: Option<String> = s.eval("localStorage.getItem('gallery.theme')");
    assert_eq!(left, None);
    assert_eq!(
        s.attr("[data-state='cookie'] [data-cookie]", "data-cookie")
            .as_deref(),
        Some("scheme=dark")
    );
    // Once: with a cookie, a word under the key is not read again.
    let _ = s.eval_json("localStorage.setItem('gallery.theme', 'light')");
    s.reload();
    s.wait_until(
        "document.documentElement.dataset.galleryReady === '1'",
        20_000,
    );
    s.wait_until(
        "document.querySelector(\"[data-state='now'] [data-look]\").dataset.look === 'aba-dark'",
        5_000,
    );
    assert_eq!(theme_cookie(&s).as_deref(), Some("scheme=dark"));
    let left: Option<String> = s.eval("localStorage.getItem('gallery.theme')");
    assert_eq!(left.as_deref(), Some("light"));
    s.assert_clean();

    // aba-boot.js does the same for the key its tag names (data-legacy-key), and takes the
    // app's default palette from its tag (data-palette) where the person picked none.
    s.open_raw("/maud");
    let _ = s.eval_json(
        "document.cookie = 'aba_theme=; Max-Age=0; Path=/'; localStorage.setItem('other.theme', 'light')",
    );
    assert_eq!(theme_cookie(&s), None);
    let _ = s.eval_json(
        "(() => { const tag = document.createElement('script'); tag.src = '/aba/aba-boot.js'; \
         tag.dataset.legacyKey = 'other.theme'; tag.dataset.palette = 'ember'; document.head.append(tag); })()",
    );
    s.wait_until(
        "document.documentElement.getAttribute('data-theme') === 'light'",
        5_000,
    );
    assert_eq!(html_attr(&s, "data-palette").as_deref(), Some("ember"));
    assert_eq!(theme_cookie(&s).as_deref(), Some("scheme=light"));
    let left: Option<String> = s.eval("localStorage.getItem('other.theme')");
    assert_eq!(left, None);
    // Its domain rule is the Rust one (aba_core::theme::cookie_domain).
    for (host, want) in [
        ("day.abaserver.net", Some("abaserver.net")),
        ("abaserver.net", Some("abaserver.net")),
        ("Cook.AbaServer.net.", Some("abaserver.net")),
        ("127.0.0.1", None),
        ("localhost", None),
        ("notabaserver.net", None),
        ("abaserver.net.example", None),
        (".abaserver.net", None),
    ] {
        let got: Option<String> = s.eval(&format!("window.abaTheme.domain({})", js_string(host)));
        assert_eq!(got.as_deref(), want, "{host}");
        assert_eq!(aba_kit::theme::cookie_domain(host), want, "{host}");
    }
    // Its own API sets a part and keeps the other.
    let kept: bool = s.eval("window.abaTheme.set({ palette: 'ocean' })");
    assert!(kept);
    assert_eq!(
        theme_cookie(&s).as_deref(),
        Some("scheme=light&palette=ocean")
    );
    assert_eq!(html_attr(&s, "data-palette").as_deref(), Some("ocean"));
    s.assert_clean();
}

/// The colours of one preview block (see the gallery's palettes page).
#[derive(Debug, Deserialize)]
struct Sample {
    page_bg: String,
    text: String,
    muted: String,
    link: String,
    primary_bg: String,
    primary_fg: String,
    pressed_bg: String,
    pressed_fg: String,
    danger_bg: String,
    danger_fg: String,
    card_bg: String,
    card_text: String,
    card_muted: String,
    note_bg: String,
    note_fg: String,
    error_bg: String,
    error_text: String,
    track_bg: String,
    // 0.5.3: the status tokens.
    ok: String,
    ok_note_bg: String,
    ok_note_fg: String,
    ok_note_body: String,
    info: String,
    info_note_bg: String,
    info_note_fg: String,
    info_note_body: String,
}

const SAMPLE_JS: &str = r#"((scope) => {
  const q = (s) => scope.querySelector(s);
  const c = (s, p) => getComputedStyle(q(s)).getPropertyValue(p);
  return {
    page_bg: getComputedStyle(scope).backgroundColor,
    text: c("[data-sample='text']", "color"),
    muted: c("[data-sample='muted']", "color"),
    link: c("[data-sample='link']", "color"),
    primary_bg: c("[data-sample='primary']", "background-color"),
    primary_fg: c("[data-sample='primary']", "color"),
    pressed_bg: c("[data-sample='pressed']", "background-color"),
    pressed_fg: c("[data-sample='pressed']", "color"),
    danger_bg: c("[data-sample='danger']", "background-color"),
    danger_fg: c("[data-sample='danger']", "color"),
    card_bg: c("[data-sample='card']", "background-color"),
    card_text: c("[data-sample='card-text']", "color"),
    card_muted: c("[data-sample='card-muted']", "color"),
    note_bg: c("[data-sample='note']", "background-color"),
    note_fg: c("[data-sample='note']", "color"),
    error_bg: c("[data-sample='error']", "background-color"),
    error_text: c("[data-sample='error'] .error-title", "color"),
    track_bg: c(".toggle-track", "background-color"),
    ok: c("[data-sample='ok']", "color"),
    ok_note_bg: c("[data-sample='ok-note']", "background-color"),
    ok_note_fg: c("[data-sample='ok-note-text']", "color"),
    ok_note_body: c("[data-sample='ok-note-body']", "color"),
    info: c("[data-sample='info']", "color"),
    info_note_bg: c("[data-sample='info-note']", "background-color"),
    info_note_fg: c("[data-sample='info-note-text']", "color"),
    info_note_body: c("[data-sample='info-note-body']", "color"),
  };
})"#;

fn sample(s: &Session, scope: &str) -> Sample {
    s.eval(&format!(
        "{SAMPLE_JS}(document.querySelector({}))",
        js_string(scope)
    ))
}

/// Panics unless the pairs a person reads in `set` (palette `palette`) reach their ratio, as
/// the browser drew them.
fn assert_readable(name: &str, palette: Palette, set: &Tokens, got: &Sample) {
    let rgb = |text: &str| Rgb::parse_css_rgb(text).unwrap_or_else(|| panic!("{name}: {text}"));
    let text_min = if palette == Palette::Contrast {
        7.0
    } else {
        4.5
    };
    // The browser drew the table's values: the nested data-palette and data-theme apply.
    assert_eq!(rgb(&got.page_bg), hex(set.bg), "{name}: page");
    assert_eq!(rgb(&got.card_bg), hex(set.surface), "{name}: card");
    assert_eq!(rgb(&got.primary_bg), hex(set.primary), "{name}: primary");
    assert_eq!(rgb(&got.track_bg), hex(set.primary), "{name}: switch on");
    assert_eq!(rgb(&got.ok), hex(set.ok), "{name}: ok");
    assert_eq!(rgb(&got.ok_note_bg), hex(set.ok_bg), "{name}: ok-bg");
    assert_eq!(rgb(&got.info), hex(set.info), "{name}: info");
    assert_eq!(rgb(&got.info_note_bg), hex(set.info_bg), "{name}: info-bg");
    for (what, fg, bg) in [
        ("ok", &got.ok, &got.page_bg),
        ("ok note", &got.ok_note_fg, &got.ok_note_bg),
        ("text in an ok box", &got.ok_note_body, &got.ok_note_bg),
        ("info", &got.info, &got.page_bg),
        ("info note", &got.info_note_fg, &got.info_note_bg),
        (
            "text in an info box",
            &got.info_note_body,
            &got.info_note_bg,
        ),
        ("text", &got.text, &got.page_bg),
        ("muted", &got.muted, &got.page_bg),
        ("link", &got.link, &got.page_bg),
        ("primary button", &got.primary_fg, &got.primary_bg),
        ("pressed button", &got.pressed_fg, &got.pressed_bg),
        ("danger button", &got.danger_fg, &got.danger_bg),
        ("card text", &got.card_text, &got.card_bg),
        ("card muted", &got.card_muted, &got.card_bg),
        ("note", &got.note_fg, &got.note_bg),
        ("error box", &got.error_text, &got.error_bg),
    ] {
        let r = ratio(rgb(fg), rgb(bg));
        assert!(
            r >= text_min,
            "{name}: {what} {fg} on {bg} = {r:.2} < {text_min}"
        );
    }
}

#[test]
fn every_palette_passes_the_contrast_test_in_the_browser() {
    let mut s = Session::new();
    // Side by side, each block in its own palette and scheme, on a light page and a dark one.
    for view in [
        View::desktop().light().lang("en"),
        View::desktop().dark().lang("en"),
    ] {
        s.open("/themes/palettes", view);
        s.assert_clean();
        for (name, palette, dark) in PREVIEWS {
            let got = sample(&s, &format!("[data-state='{name}'] .theme-preview"));
            assert_readable(name, palette, tokens::tokens(palette, dark), &got);
        }
    }
    s.screenshot("palettes-on-dark");
    // The page itself in each palette and picked scheme (the gallery's switches on <html>).
    for (name, palette, dark) in PREVIEWS {
        let view = View::phone().palette(palette.name()).lang("en");
        let view = if dark { view.dark() } else { view.light() };
        s.open("/themes/palettes", view);
        let set = tokens::tokens(palette, dark);
        assert_eq!(
            colour(&s, "body", "background-color"),
            hex(set.bg),
            "{name}"
        );
        assert_eq!(colour(&s, "body", "color"), hex(set.text), "{name}");
        s.assert_clean();
    }
    // The system's scheme (no data-theme): a maud page, the browser set to dark, a palette from
    // the cookie. The maud gallery writes the query's scheme and palette over the cookie, so the
    // page is opened without a query (`open_raw` keeps the dark view `open_page` set).
    s.open_page("/maud", View::desktop().dark().lang("en"));
    s.open_raw("/maud?lang=en");
    assert_eq!(html_attr(&s, "data-theme"), None);
    assert_eq!(
        colour(&s, "body", "background-color"),
        hex(tokens::ABA_DARK.bg)
    );
    let _ = s.eval_json("document.cookie = 'aba_theme=palette=ember; Path=/'");
    s.reload();
    assert_eq!(html_attr(&s, "data-palette").as_deref(), Some("ember"));
    assert_eq!(html_attr(&s, "data-theme"), None);
    assert_eq!(
        colour(&s, "body", "background-color"),
        hex(tokens::EMBER_DARK.bg)
    );
    assert_eq!(colour(&s, "body", "color"), hex(tokens::EMBER_DARK.text));
    s.assert_clean();
    // The table passes on its own too (the host test checks every pair of every set).
    assert!(tokens::contrast_failures().is_empty());
}

#[test]
fn forced_colors_keep_every_state_visible() {
    let mut s = Session::new();
    s.open("/themes/forced-colors", View::desktop().light().lang("en"));
    let on = "[data-sample='switch-on'] .toggle-track";
    let off = "[data-sample='switch-off'] .toggle-track";
    // Without forced colours the switch is the palette's.
    assert_eq!(
        colour(&s, on, "background-color"),
        hex(tokens::ABA_LIGHT.primary)
    );

    s.forced_colors(true);
    let mark = system_colour(&s, "Highlight");
    let mark_text = system_colour(&s, "HighlightText");
    assert_ne!(mark, mark_text);
    for (what, selected, other, property) in [
        ("switch", on, off, "background-color"),
        (
            "segmented",
            "[data-sample='pressed']",
            "[data-sample='unpressed']",
            "background-color",
        ),
        (
            "button",
            "[data-sample='btn-pressed']",
            "[data-sample='btn-unpressed']",
            "background-color",
        ),
        (
            "chip",
            "[data-sample='chip-on']",
            "[data-sample='chip-off']",
            "background-color",
        ),
        (
            "swatch",
            "[data-state='swatches'] button.swatch[aria-pressed='true']",
            "[data-state='swatches'] button.swatch[aria-pressed='false']",
            "background-color",
        ),
        (
            "tab",
            "[data-sample='tab-on']",
            "[data-state='tabs'] .tab[aria-selected='false']",
            "color",
        ),
    ] {
        assert_eq!(colour(&s, selected, property), mark, "{what}: the state");
        assert_ne!(colour(&s, other, property), mark, "{what}: the other");
    }
    // A filled state's label stays readable: HighlightText, and not adjusted (the browser's
    // Canvas backplate behind the text would hide it).
    for filled in [
        "[data-sample='pressed']",
        "[data-sample='btn-pressed']",
        "[data-sample='chip-on']",
        "[data-state='swatches'] button.swatch[aria-pressed='true']",
    ] {
        assert_eq!(colour(&s, filled, "color"), mark_text, "{filled}");
        let adjust: String = s.eval(&format!(
            "getComputedStyle(document.querySelector({})).forcedColorAdjust",
            js_string(filled)
        ));
        assert_eq!(adjust, "none", "{filled}");
    }
    // The focus ring from a key: the system's highlight, solid, 3 px.
    s.click("[data-sample='unpressed']");
    s.press("Shift+Tab");
    let ring: String = s.eval(
        "(() => { const e = document.activeElement; const c = getComputedStyle(e); \
         return e.matches(':focus-visible') + ' ' + c.outlineStyle + ' ' + c.outlineWidth + ' ' + c.outlineColor; })()",
    );
    // Chrome on Linux draws the forced ring with the highlight at 0.8 alpha
    // (`rgba(5, 0, 73, 0.8)`), on Windows opaque: the colour's channels are what counts.
    let opaque = ring
        .replacen("rgba(", "rgb(", 1)
        .rsplit_once(", ")
        .filter(|_| ring.contains("rgba("))
        .map_or(ring.clone(), |(head, _alpha)| format!("{head})"));
    assert_eq!(
        opaque,
        format!("true solid 3px {}", mark.css_rgb()),
        "{ring}"
    );
    s.screenshot("forced-colors-on");
    s.assert_clean();
    // Back to the palette's colours (after the switch's short transition).
    s.forced_colors(false);
    s.wait_until(
        &format!(
            "getComputedStyle(document.querySelector({})).backgroundColor === {}",
            js_string(on),
            js_string(&hex(tokens::ABA_LIGHT.primary).css_rgb())
        ),
        2_000,
    );
}

// ---- 0.4.1 fixes -----------------------------------------------------------------------------

/// The value of the focused element (`""` when it has none).
fn focused_value(s: &Session) -> String {
    s.eval("(document.activeElement && document.activeElement.value) || ''")
}

#[test]
fn the_scheme_buttons_are_one_tab_stop_with_the_arrow_keys() {
    let mut s = Session::new();
    s.open("/themes/picker", View::desktop().light().lang("en"));
    let schemes = "[data-state='live'] .segmented-options button";
    let stops = |s: &Session| -> Vec<String> {
        s.eval(&format!(
            "[...document.querySelectorAll({})].map(b => b.getAttribute('tabindex') || '')",
            js_string(schemes)
        ))
    };
    // One Tab stop: the chosen scheme.
    let first = stops(&s);
    assert_eq!(first.len(), 3);
    assert_eq!(first.iter().filter(|t| *t == "0").count(), 1, "{first:?}");
    assert_eq!(first.iter().filter(|t| *t == "-1").count(), 2, "{first:?}");
    let chosen = format!("{schemes}[tabindex='0']");
    assert_eq!(s.attr(&chosen, "aria-pressed").as_deref(), Some("true"));
    assert_eq!(s.attr(&chosen, "value").as_deref(), Some("light"));

    // The arrows choose and move the focus (wrapping), Home and End go to the ends.
    s.focus(&chosen);
    s.press("ArrowRight");
    s.wait_until(
        "document.documentElement.getAttribute('data-theme') === 'dark'",
        5_000,
    );
    assert_eq!(focused_value(&s), "dark");
    assert_eq!(
        s.attr(&format!("{schemes}[value='dark']"), "tabindex")
            .as_deref(),
        Some("0")
    );
    assert_eq!(
        s.attr(&format!("{schemes}[value='light']"), "tabindex")
            .as_deref(),
        Some("-1")
    );
    s.press("ArrowRight");
    s.wait_until(
        "!document.documentElement.hasAttribute('data-theme')",
        5_000,
    );
    assert_eq!(focused_value(&s), "system");
    s.press("End");
    s.wait_until(
        "document.documentElement.getAttribute('data-theme') === 'dark'",
        5_000,
    );
    assert_eq!(focused_value(&s), "dark");
    s.press("Home");
    assert_eq!(focused_value(&s), "system");
    assert_eq!(theme_cookie(&s).as_deref(), Some("scheme=system"));

    // Tab leaves the schemes for the first swatch; Shift+Tab comes back to the chosen scheme.
    s.press("Tab");
    let swatch = s.focused();
    assert!(swatch.class.contains("swatch"), "{swatch:?}");
    s.press("Shift+Tab");
    assert_eq!(focused_value(&s), "system");
    s.assert_clean();
}

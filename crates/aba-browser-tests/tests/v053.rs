//! 0.5.3: Ember is an app's former look, the status tokens `--ok` and `--info`, and the
//! data section without export and import. Every page of the gallery and of the maud gallery in
//! Ember light and dark at 320, 390 and 1280 px (clean, no overflow, the Ember values drawn and
//! every token pair a person reads at its ratio), and the server-data state of the settings.

use aba_browser_tests::{Session, View, WIDTHS, js_string};
use aba_kit::theme::Palette;
use aba_kit::theme::contrast::{Rgb, ratio};
use aba_kit::theme::tokens::{self, CHECKS, Tokens};

/// The links of an index page that start with `prefix` (`/widgets/`), in page order, once each.
fn links(s: &Session, prefix: &str) -> Vec<String> {
    let hrefs: Vec<String> = s.eval(&format!(
        "[...document.querySelectorAll('a[href]')].map(a => a.getAttribute('href')).filter(h => h.startsWith({}))",
        js_string(prefix)
    ));
    let mut out: Vec<String> = Vec::new();
    for href in hrefs {
        let page = href.split(['?', '#']).next().unwrap_or(&href).to_string();
        if page.len() > prefix.len() && !out.contains(&page) {
            out.push(page);
        }
    }
    out
}

/// The colour a token resolves to where `scope` sits (a probe element appended to it).
fn token(s: &Session, scope: &str, name: &str) -> Rgb {
    let css: String = s.eval(&format!(
        "(() => {{ const p = document.createElement('div'); p.style.background = 'var({name})'; \
         document.querySelector({}).append(p); const c = getComputedStyle(p).backgroundColor; \
         p.remove(); return c; }})()",
        js_string(scope)
    ));
    Rgb::parse_css_rgb(&css).unwrap_or_else(|| panic!("{name}: {css}"))
}

/// The table's value of `name` in `set`.
fn hex(set: &Tokens, name: &str) -> Rgb {
    Rgb::parse_hex(set.get(name).unwrap_or_else(|| panic!("{name}"))).expect("a hex colour")
}

/// Panics unless the page under `scope` draws `set` and every check passes as drawn.
fn assert_ember_drawn(s: &Session, scope: &str, set: &Tokens, what: &str) {
    for (name, _) in set.entries() {
        if matches!(name, "--shadow" | "--scrim" | "--scrim-strong") {
            continue;
        }
        assert_eq!(token(s, scope, name), hex(set, name), "{what}: {name}");
    }
    for check in CHECKS {
        let r = ratio(token(s, scope, check.fg), token(s, scope, check.bg));
        let need = tokens::required(check, Palette::Ember);
        assert!(
            r >= need,
            "{what}: {} on {} = {r:.2} < {need} ({})",
            check.fg,
            check.bg,
            check.why
        );
    }
}

/// Every page in `paths` in Ember at every width, light and dark: clean, no overflow, Ember on
/// `<html>`. `gallery` pages wait for the gallery; the others are maud pages. The person's pick
/// is in the `aba_theme` cookie too, as when a person picked Ember: a page with an app frame of
/// its own default (the gallery's demo app is Ocean by default) then shows Ember as well.
///
/// One browser per view: in one tab, with the cookie set, the 51st page load (a tab keeps 50
/// history entries) never finished on Windows (the page's renderer stopped answering, twice at
/// the same count, on different pages); a view has at most about 30 loads.
fn check_in_ember(paths: &[String], gallery: bool) {
    let open = |s: &mut Session, path: &str, view: View| {
        if gallery {
            s.open(path, view);
        } else {
            s.open_page(path, view);
        }
    };
    for width in WIDTHS {
        for dark in [false, true] {
            let view = View::new(width).palette("ember").lang("en");
            let view = if dark { view.dark() } else { view.light() };
            let s = &mut Session::new();
            open(s, &paths[0], view);
            let _ = s.eval_json(&format!(
                "document.cookie = 'aba_theme=scheme={}&palette=ember; Path=/'",
                view.scheme
            ));
            for path in paths {
                open(s, path, view);
                s.assert_clean();
                s.assert_no_overflow();
                let palette: Option<String> =
                    s.eval("document.documentElement.getAttribute('data-palette')");
                assert_eq!(palette.as_deref(), Some("ember"), "{path} {}", view.slug());
            }
        }
    }
}

#[test]
fn ember_draws_the_former_look_and_passes_every_check() {
    let mut s = Session::new();
    for width in WIDTHS {
        for dark in [false, true] {
            let view = View::new(width).palette("ember").lang("en");
            let view = if dark { view.dark() } else { view.light() };
            let set = tokens::tokens(Palette::Ember, dark);
            s.open("/themes/palettes", view);
            s.assert_clean();
            s.assert_no_overflow();
            assert_ember_drawn(&s, "body", set, &view.slug());
            // The page itself: its background and text are the old look's.
            let body: String = s.eval("getComputedStyle(document.body).backgroundColor");
            assert_eq!(
                Rgb::parse_css_rgb(&body),
                Rgb::parse_hex(if dark { "#0b0f14" } else { "#f6f7f9" })
            );
            s.screenshot(&format!("palettes-{}", view.slug()));
            s.open("/flows/settings", view);
            s.assert_clean();
            s.assert_no_overflow();
            s.screenshot(&format!("settings-{}", view.slug()));
        }
    }
    // The picker's Ember swatch is drawn in the new values (its half of the accent).
    s.open("/themes/picker", View::phone().light().lang("en"));
    let swatch = "[data-state='live'] .swatch[value='ember']";
    assert!(s.exists(swatch), "the Ember swatch");
    assert_eq!(
        token(&s, swatch, "--primary"),
        hex(&tokens::EMBER_LIGHT, "--primary")
    );
    assert_eq!(s.text(swatch), "Ember");
    s.assert_clean();
}

/// The pages of the gallery's `areas`, read from their index pages.
fn gallery_pages(areas: &[&str]) -> Vec<String> {
    let mut s = Session::new();
    let mut paths = Vec::new();
    for area in areas {
        s.open(&format!("/{area}"), View::desktop().lang("en"));
        paths.extend(links(&s, &format!("/{area}/")));
    }
    // It breaks the layout rules on purpose (v0130_layout).
    paths.retain(|path| path != "/flows/layout-wrong");
    paths
}

#[test]
fn every_gallery_page_in_ember_existing_and_widgets() {
    let paths = gallery_pages(&["existing", "widgets"]);
    assert!(paths.len() > 20, "{paths:?}");
    check_in_ember(&paths, true);
}

#[test]
fn every_gallery_page_in_ember_flows_and_themes() {
    let paths = gallery_pages(&["flows", "themes"]);
    assert!(paths.len() > 15, "{paths:?}");
    check_in_ember(&paths, true);
}

#[test]
fn every_maud_page_in_ember() {
    let mut paths = vec!["/maud".to_string()];
    {
        let mut s = Session::new();
        s.open_page("/maud", View::desktop().lang("en"));
        paths.extend(links(&s, "/maud/"));
    }
    assert!(paths.len() > 5, "{paths:?}");
    check_in_ember(&paths, false);
}

#[test]
fn a_data_section_without_export_and_import_shows_the_apps_words_only() {
    let mut s = Session::new();
    for view in [
        View::small_phone().palette("ember").light().lang("en"),
        View::desktop().palette("ember").dark().lang("de"),
    ] {
        s.open("/flows/settings", view);
        let sec = "[data-state='data-on-server']";
        let data = format!("{sec} section.settings-section:not(.danger-zone)");
        assert_eq!(s.count(&data), 1);
        // Its heading names the region, its line and the app's warning are there ...
        let heading = s.text(&format!("{data} h2"));
        assert!(heading == "Data" || heading == "Daten", "{heading}");
        assert!(s.exists(&format!("{data} > p.note")));
        // ... and nothing to export or import.
        assert_eq!(s.count(&format!("{data} .btn-row")), 0);
        assert_eq!(s.count(&format!("{data} button")), 0);
        assert_eq!(s.count(&format!("{data} input")), 0);
        // The section beside the other data sections keeps both (the 0.5.2 state).
        assert_eq!(
            s.count("[data-state='data'] .btn-row > button.btn, [data-state='data'] .btn-row > label.file-btn"),
            2
        );
        // The app's delete everything without a safety copy offers none.
        let wipe = format!("{sec} section.danger-zone");
        assert_eq!(s.count(&wipe), 1);
        assert_eq!(s.count(&format!("{wipe} input[type='checkbox']")), 0);
        assert!(s.exists(&format!("{wipe} .btn-row .btn.danger")));
        // Its line is the app's own and names the server's copy, not "on this device".
        let line = s.text(&format!("{wipe} > p"));
        assert!(line.contains("Server") || line.contains("server"), "{line}");
        assert!(
            !line.contains("this device") && !line.contains("diesem Gerät"),
            "{line}"
        );
        s.assert_clean();
        s.assert_no_overflow();
    }
    s.open("/flows/settings", View::phone().lang("en"));
    s.assert_ax("region", "Data");
    s.assert_clean();
}

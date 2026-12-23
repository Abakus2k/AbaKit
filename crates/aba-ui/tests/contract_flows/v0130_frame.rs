//! The app frame's offline line, its start and the page one screen high (0.13.0): fixtures
//! `flows/offline-line*` and `flows/app-frame-one-screen`. What moves, what is heard and the sizes are
//! tested in the browser (crates/aba-browser-tests/tests/v0130_head.rs and v0130_one_screen.rs).

use super::*;

/// Every fixture this file compares.
pub(super) const TESTED: &[&str] = &[
    "flows/app-frame-one-screen",
    "flows/offline-line",
    "flows/offline-line-frame",
];

fn nav() -> Vec<NavLink> {
    vec![NavLink::new("/", "Start"), NavLink::new("/live", "Live")]
}

#[test]
fn the_offline_note_on_one_line() {
    let line = |lang, offline: bool| {
        in_lang(lang, move || {
            view! { <OfflineNote on_retry=Callback::new(|()| ()) offline one_line=true /> }
                .to_html()
        })
    };
    check("flows/offline-line", &line(Lang::English, true));
    // Online the region stays, empty: nothing is said on the first paint.
    assert_eq!(
        aba_contract::norm(&line(Lang::English, false)),
        "<div class=\"offline-note one-line\" role=\"status\"></div>"
    );
    let german = line(Lang::German, true);
    assert!(
        german.contains("Du bist offline.") && german.contains("Jetzt versuchen"),
        "{german}"
    );
}

/// A frame with the offline line.
fn with_note(offline: bool, full_screen: bool, reconnects: bool) -> String {
    en(move || {
        if reconnects {
            view! {
                <AppFrame
                    app="Planner"
                    nav=nav()
                    path="/live"
                    lang=Lang::English
                    full_screen
                    offline_note=true
                    offline
                    on_reconnect=Callback::new(|()| ())
                >
                    <p>"A page"</p>
                </AppFrame>
            }
            .into_any()
        } else {
            view! {
                <AppFrame
                    app="Planner"
                    nav=nav()
                    path="/live"
                    lang=Lang::English
                    full_screen
                    offline_note=true
                    offline
                    offline_text="Offline. Changes are kept."
                >
                    <p>"A page"</p>
                </AppFrame>
            }
            .into_any()
        }
        .to_html()
    })
}

#[test]
fn the_frame_keeps_a_place_for_the_offline_line() {
    check("flows/offline-line-frame", &with_note(true, false, false));
    let online = aba_contract::norm(&with_note(false, false, false));
    let place = "<main class=\"main\" id=\"main\" tabindex=\"-1\"><div class=\"frame-note\">\
                 <div class=\"offline-note one-line\" role=\"status\"></div></div><p>A page</p></main>";
    assert!(online.contains(place), "{online}");
    // With a callback the line has its button and the built-in words.
    let button = with_note(true, false, true);
    assert!(
        button.contains("You are offline.") && button.contains("aria-label=\"Try now\""),
        "{button}"
    );
    // A full-screen view places a note itself.
    let full = with_note(true, true, true);
    assert!(
        !full.contains("frame-note") && !full.contains("offline-note"),
        "{full}"
    );
    assert!(full.contains("A page"), "{full}");
}

#[test]
fn a_page_one_screen_high_is_a_class_of_the_shell() {
    let html = |one_screen: bool| {
        en(move || {
            view! {
                <AppFrame app="Planner" nav=nav() path="/live" lang=Lang::English one_screen>
                    <p>"A page"</p>
                </AppFrame>
            }
            .to_html()
        })
    };
    check("flows/app-frame-one-screen", &html(true));
    // Nothing else changes with it.
    assert_eq!(
        aba_contract::norm(&html(true)).replace("one-screen shell", "shell"),
        aba_contract::norm(&html(false))
    );
}

#[test]
fn until_the_app_is_ready_the_frame_shows_the_navigation_and_a_spinner() {
    let html = |ready: bool| {
        en(move || {
            view! {
                <AppFrame app="Planner" nav=nav() path="/live" lang=Lang::English ready>
                    <p>"A page"</p>
                </AppFrame>
            }
            .to_html()
        })
    };
    let waiting = html(false);
    aba_contract::assert_styled(&waiting, aba_kit::theme::CSS, &[]);
    let norm = aba_contract::norm(&waiting);
    let spinner = "<main class=\"main\" id=\"main\" tabindex=\"-1\">\
                   <div class=\"loading\" role=\"status\"><span aria-hidden=\"true\" class=\"spinner\"></span>\
                   <span>Loading …</span></div></main>";
    assert!(norm.contains(spinner), "{norm}");
    assert!(norm.contains("href=\"/live\""), "{norm}");
    // Ready from the start, the frame is the one without the prop.
    let without = en(|| {
        view! {
            <AppFrame app="Planner" nav=nav() path="/live" lang=Lang::English>
                <p>"A page"</p>
            </AppFrame>
        }
        .to_html()
    });
    assert_eq!(
        aba_contract::norm(&html(true)),
        aba_contract::norm(&without)
    );
}

/// The start markup an app copies into its `index.html` (README) is the kit's spinner inside, and its
/// class has a rule.
#[test]
fn the_start_markup_is_the_spinners() {
    let lf = |text: &str| text.replace("\r\n", "\n");
    let readme = lf(include_str!("../../../../README.md"));
    let start = readme
        .split("<div id=\"aba-start\"")
        .nth(1)
        .and_then(|rest| rest.split("</div>").next())
        .expect("the start markup in the README");
    let start = format!("<div id=\"aba-start\"{start}</div>");
    aba_contract::assert_csp_clean(&start);
    aba_contract::assert_styled(&start, aba_kit::theme::CSS, &[]);
    let spinner = aba_contract::norm(&en(|| view! { <Spinner /> }.to_html()));
    let inside = |html: &str| {
        let (_, rest) = html.split_once('>').expect("an element");
        rest.to_string()
    };
    assert_eq!(inside(&aba_contract::norm(&start)), inside(&spinner));
}

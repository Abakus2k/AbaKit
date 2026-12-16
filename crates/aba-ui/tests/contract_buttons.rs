//! The markup contract of the buttons of 0.7.0 (docs/markup-contract.md, section 2): the
//! button's own face (children), `autofocus`, an icon that is a signal, and the segmented
//! control with options that are data and options that are switched off. Each widget is
//! rendered on the host (Leptos' `ssr`) and compared with its fixture in
//! tests/contract/buttons/, which the maud twin matches too (tests/contract_buttons.rs of
//! aba-kit). What a click or a key does is tested in the browser
//! (crates/aba-browser-tests/tests/v070_buttons.rs).
//!
//! The buttons add no built-in text: the label, the name and the options are the app's own, so
//! the German and the English page differ only where the app's texts do (the second test of each
//! kind below renders in German to show that nothing is written in English by the widget).

use aba_ui::*;
use leptos::prelude::*;

fn render<V: IntoView + 'static>(lang: Lang, build: impl FnOnce() -> V) -> String {
    let html = in_lang(lang, || build().to_html());
    aba_contract::assert_csp_clean(&html);
    aba_contract::assert_styled(&html, aba_kit::theme::CSS, &[]);
    html
}

fn check<V: IntoView + 'static>(name: &str, build: impl FnOnce() -> V) -> String {
    let html = render(Lang::English, build);
    aba_contract::assert_fixture(name, &html);
    html
}

/// Every fixture of tests/contract/buttons/ this file compares.
const TESTED: &[&str] = &[
    "buttons/button-autofocus",
    "buttons/button-face",
    "buttons/button-face-named",
];

#[test]
fn every_button_fixture_is_compared() {
    aba_contract::assert_every_fixture_tested("buttons", TESTED);
}

#[test]
fn a_button_with_children_is_a_pressed_toggle_named_by_its_label() {
    check("buttons/button-face", || {
        view! {
            <Button label="Squat" pressed=true>
                <img src="/squat.png" alt="" />
            </Button>
        }
    });
    // Not pressed: `aria-pressed="false"`, the face and the name stay.
    let off = render(Lang::English, || {
        view! {
            <Button label="Squat" pressed=false>
                <img src="/squat.png" alt="" />
            </Button>
        }
    });
    assert!(off.contains(r#"aria-pressed="false""#), "{off}");
    assert!(off.contains(r#"aria-label="Squat""#), "{off}");
    // The label is not shown as text when the children are the face.
    assert!(!off.contains("<span>Squat</span>"), "{off}");
}

#[test]
fn a_face_takes_the_apps_own_name_and_markup() {
    check("buttons/button-face-named", || {
        view! {
            <Button label="Yes" aria_label="Yes, move it">
                <strong>"Yes"</strong>
                " "
                <small>"move it to tomorrow"</small>
            </Button>
        }
    });
}

#[test]
fn a_face_with_a_label_the_same_as_its_name_still_writes_the_name() {
    // A text button leaves out an aria-label that repeats its text; a face has no text.
    let plain = render(Lang::German, || view! { <Button label="Hocke" /> });
    assert!(!plain.contains("aria-label"), "{plain}");
    let face = render(Lang::German, || {
        view! {
            <Button label="Hocke" aria_label="Hocke">
                <img src="/squat.png" alt="" />
            </Button>
        }
    });
    assert!(face.contains(r#"aria-label="Hocke""#), "{face}");
}

#[test]
fn autofocus_is_the_attribute_and_only_when_asked() {
    check("buttons/button-autofocus", || {
        view! { <Button label="No" autofocus=true /> }
    });
    let plain = render(Lang::English, || view! { <Button label="No" /> });
    assert!(!plain.contains("autofocus"), "{plain}");
}

#[test]
fn the_icon_of_a_button_may_be_a_signal_a_value_or_none() {
    let paused = RwSignal::new(true);
    let icon = Signal::derive(move || {
        if paused.get() {
            Icon::Play
        } else {
            Icon::Pause
        }
    });
    let play = render(Lang::English, || view! { <Button label="Go" icon /> });
    paused.set(false);
    let pause = render(Lang::English, || view! { <Button label="Go" icon /> });
    assert_ne!(play, pause, "the drawing follows the signal");
    let fixed = render(Lang::English, || {
        view! { <Button label="Go" icon=Icon::Pause /> }
    });
    assert_eq!(pause, fixed, "a signal draws what the same value draws");
    let nothing: Option<Icon> = None;
    let none = render(Lang::English, || {
        view! { <Button label="Go" icon=nothing /> }
    });
    assert!(!none.contains("<svg"), "{none}");
    // IconButton and LinkButton take the same.
    let icon_only = render(Lang::English, || view! { <IconButton icon label="Go" /> });
    assert!(icon_only.contains("<svg"), "{icon_only}");
    let link = render(Lang::English, || {
        view! { <LinkButton href="/x" label="Go" icon /> }
    });
    assert!(link.contains("<svg"), "{link}");
}

// ---- Segmented -----------------------------------------------------------------------------

fn ranges() -> Vec<(u8, Signal<String>)> {
    [(1u8, "Day"), (7, "Week"), (30, "Month")]
        .into_iter()
        .map(|(value, text)| (value, Signal::stored(text.to_string())))
        .collect()
}

/// The `disabled` and `tabindex` of each button, in order, read out of the markup.
fn buttons_of(html: &str) -> Vec<(bool, String)> {
    html.split("<button")
        .skip(1)
        .map(|part| {
            let head = part.split('>').next().unwrap_or_default();
            let tab = head
                .split("tabindex=\"")
                .nth(1)
                .and_then(|rest| rest.split('"').next())
                .unwrap_or_default()
                .to_string();
            (head.contains("disabled"), tab)
        })
        .collect()
}

#[test]
fn segmented_options_may_be_a_vec_or_a_signal() {
    let chosen = RwSignal::new(7u8);
    let from_vec = render(Lang::English, || {
        view! { <Segmented label="Range" options=ranges() value=chosen /> }
    });
    let from_signal = render(Lang::English, || {
        let options = RwSignal::new(ranges());
        view! { <Segmented label="Range" options value=chosen /> }
    });
    assert_eq!(
        from_vec.replace("<!---->", ""),
        from_signal.replace("<!---->", "")
    );
    assert_eq!(from_vec.matches("<button").count(), 3, "{from_vec}");
    assert!(
        from_vec.contains(r#"aria-pressed="true""#) && from_vec.contains("Week"),
        "{from_vec}"
    );
}

#[test]
fn a_disabled_option_is_a_disabled_button_and_never_the_tab_stop() {
    let chosen = RwSignal::new(1u8);
    let html = render(Lang::English, || {
        view! {
            <Segmented
                label="Range"
                options=ranges()
                value=chosen
                option_disabled=Callback::new(|range: u8| range == 1 || range == 30)
            />
        }
    });
    // Day is chosen but off: the first option that is on takes the Tab stop.
    assert_eq!(
        buttons_of(&html),
        vec![
            (true, "-1".to_string()),
            (false, "0".to_string()),
            (true, "-1".to_string())
        ],
        "{html}"
    );
    let on = RwSignal::new(30u8);
    let html = render(Lang::German, || {
        view! {
            <Segmented
                label="Zeitraum"
                options=ranges()
                value=on
                option_disabled=Callback::new(|range: u8| range == 7)
            />
        }
    });
    assert_eq!(
        buttons_of(&html),
        vec![
            (false, "-1".to_string()),
            (true, "-1".to_string()),
            (false, "0".to_string())
        ],
        "{html}"
    );
}

#[test]
fn a_disabled_control_disables_every_option() {
    let chosen = RwSignal::new(1u8);
    let html = render(Lang::English, || {
        view! { <Segmented label="Range" options=ranges() value=chosen disabled=true /> }
    });
    assert!(buttons_of(&html).iter().all(|(off, _)| *off), "{html}");
    // Nothing can have the focus: the chosen one stays the nominal stop, as before 0.7.0.
    assert_eq!(buttons_of(&html)[0].1, "0", "{html}");
}

//! The markup contract of the fields and forms of 0.9.0 (docs/markup-contract.md, section 1):
//! the colour field, the text field whose label only a screen reader reads, the radio group with
//! a control beside each option and the editor frame whose Save is held. Each is rendered on the
//! host (Leptos' `ssr`) and compared with its fixture in tests/contract/fields/, which the maud
//! twin matches too (tests/contract_fields.rs of aba-kit). What a key or a click does is tested in
//! the browser (crates/aba-browser-tests/tests/v090_fields.rs).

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

/// Every fixture of tests/contract/fields/ this file compares.
const TESTED: &[&str] = &[
    "fields/editor-save-held",
    "fields/field-color",
    "fields/field-color-automatic",
    "fields/field-color-plain",
    "fields/field-text-hidden-label",
    "fields/radio-group-trailing",
];

#[test]
fn every_field_fixture_is_compared() {
    aba_contract::assert_every_fixture_tested("fields", TESTED);
}

// ---- ColorField ------------------------------------------------------------------------------

#[test]
fn a_colour_field_shows_the_chosen_colour_and_offers_automatic() {
    check("fields/field-color", || {
        let accent = RwSignal::new(Some("#2F6B3A".to_string()));
        view! {
            <ColorField
                label="Accent colour"
                bind=accent
                automatic=true
                name="accent"
                help="Used for the item's tag."
            />
        }
    });
}

#[test]
fn without_a_colour_the_automatic_box_is_ticked_and_the_input_shows_the_fallback() {
    check("fields/field-color-automatic", || {
        let accent = RwSignal::new(None::<String>);
        view! {
            <ColorField
                label="Accent colour"
                bind=accent
                automatic=true
                fallback="#2F6B3A"
                name="accent"
            />
        }
    });
}

#[test]
fn a_colour_field_without_the_box_is_the_input_alone() {
    check("fields/field-color-plain", || {
        let colour = RwSignal::new(None::<String>);
        view! {
            <ColorField
                label="Colour"
                bind=colour
                name="colour"
                error="Pick a colour."
            />
        }
    });
}

#[test]
fn the_automatic_box_speaks_german_and_takes_the_apps_own_words() {
    let german = render(Lang::German, || {
        let accent = RwSignal::new(None::<String>);
        view! { <ColorField label="Farbe" bind=accent automatic=true /> }
    });
    assert!(german.contains("Automatisch"), "{german}");
    let own = render(Lang::English, || {
        let accent = RwSignal::new(None::<String>);
        view! { <ColorField label="Colour" bind=accent automatic_label="From the name" /> }
    });
    assert!(own.contains("From the name"), "{own}");
    assert!(!own.contains("Automatic<"), "{own}");
    // A colour a colour input cannot take is the fallback, not a broken value.
    let odd = render(Lang::English, || {
        let accent = RwSignal::new(Some("green".to_string()));
        view! { <ColorField label="Colour" bind=accent fallback="#ff8800" /> }
    });
    assert!(odd.contains(r##"value="#ff8800""##), "{odd}");
}

// ---- TextField: a hidden label ---------------------------------------------------------------

#[test]
fn a_text_field_label_may_be_for_a_screen_reader_only() {
    check("fields/field-text-hidden-label", || {
        let title = RwSignal::new("Tomato soup".to_string());
        view! { <TextField label="Rename Tomato soup" bind=title name="title" hide_label=true /> }
    });
    let shown = render(Lang::English, || {
        let title = RwSignal::new(String::new());
        view! { <TextField label="Title" bind=title /> }
    });
    assert!(
        shown.contains(r#"class="field">"#) && !shown.contains("sr-only"),
        "{shown}"
    );
}

// ---- RadioGroup: a control beside an option --------------------------------------------------

fn play(value: String) -> AnyView {
    let label = format!("Play {}", if value == "a" { "Bell" } else { "Chime" });
    view! {
        <button class="icon-btn" type="button" aria-label=label.clone() title=label>
            "P"
        </button>
    }
    .into_any()
}

#[test]
fn an_option_may_have_a_control_beside_its_card_outside_the_label() {
    check("fields/radio-group-trailing", || {
        let clip = RwSignal::new("a".to_string());
        view! {
            <RadioGroup
                label="Clip"
                bind=clip
                name="clip"
                options=vec![
                    RadioOption::new("a".to_string(), "Bell"),
                    RadioOption::new("b".to_string(), "Chime").hint("Soft"),
                ]
                option_trailing=Callback::new(play)
            />
        }
    });
    // The row form has no room for it: the markup is the row's own.
    let row = render(Lang::English, || {
        let clip = RwSignal::new("a".to_string());
        view! {
            <RadioGroup
                label="Clip"
                bind=clip
                row=true
                options=vec![RadioOption::new("a".to_string(), "Bell")]
                option_trailing=Callback::new(play)
            />
        }
    });
    assert!(!row.contains("radio-option"), "{row}");
    // Without the prop no wrapper is written.
    let plain = render(Lang::English, || {
        let clip = RwSignal::new("a".to_string());
        view! { <RadioGroup label="Clip" bind=clip options=vec![RadioOption::new("a".to_string(), "Bell")] /> }
    });
    assert!(!plain.contains("radio-option"), "{plain}");
}

// ---- EditorFrame: Save held ------------------------------------------------------------------

#[test]
fn a_held_save_is_aria_disabled_and_named_by_its_reason() {
    let html = check("fields/editor-save-held", || {
        view! {
            <EditorFrame
                dirty=true
                on_save=Callback::new(|()| ())
                on_discard=Callback::new(|()| ())
                can_save=false
                save_hold="Checking the text ..."
            >
                <p>"Fields"</p>
            </EditorFrame>
        }
    });
    assert!(
        !html.contains(" disabled"),
        "the button stays reachable: {html}"
    );
}

#[test]
fn a_save_that_is_not_held_looks_as_it_always_did() {
    for held in [None, Some(true)] {
        let html = render(Lang::English, || {
            view! {
                <EditorFrame
                    dirty=true
                    on_save=Callback::new(|()| ())
                    on_discard=Callback::new(|()| ())
                    can_save=held
                    save_hold="Not shown while Save is free."
                >
                    <p>"Fields"</p>
                </EditorFrame>
            }
        });
        aba_contract::assert_fixture("flows/editor-dirty", &html);
    }
    // A hold without a reason is only the disabled look.
    let bare = render(Lang::English, || {
        view! {
            <DiscardBar on_discard=Callback::new(|()| ()) can_save=false />
        }
    });
    assert!(
        bare.contains(r#"aria-disabled="true""#) && !bare.contains("discard-hold"),
        "{bare}"
    );
}

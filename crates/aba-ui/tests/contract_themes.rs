//! The markup contract of the theme picker (docs/markup-contract.md,
//! section 4): the widget rendered to HTML on the host (Leptos' `ssr`, in `aba_ui::in_lang`) and
//! compared with its fixture in tests/contract/themes/ by `aba_contract::assert_fixture`, which
//! aba-kit's server-rendered form (the theme page, `/aba/theme`) matches too.

use aba_ui::*;
use leptos::prelude::*;

/// The picker with `choice` over the default look, in `lang`, as HTML.
fn picker(lang: Lang, choice: ThemeChoice) -> String {
    in_lang(lang, || {
        let state = ThemeState::new(Look::default(), choice);
        view! { <ThemePicker back="/settings" state /> }.to_html()
    })
}

#[test]
fn the_picker_with_ember_and_dark_chosen() {
    let html = picker(
        Lang::English,
        ThemeChoice::new(Scheme::Dark, Palette::Ember),
    );
    aba_contract::assert_fixture("themes/theme-picker", &html);
    aba_contract::assert_csp_clean(&html);
    aba_contract::assert_styled(&html, aba_kit::theme::CSS, &[]);
}

#[test]
fn the_picker_with_a_theme_of_its_own_and_without_the_switch() {
    let look = Look::new(Scheme::Dark, Palette::Ember);
    let html = in_lang(Lang::English, || {
        view! { <ThemePicker back="/settings" state=ThemeState::new_own(look) /> }.to_html()
    });
    aba_contract::assert_fixture("themes/theme-picker-own", &html);
    aba_contract::assert_csp_clean(&html);
    aba_contract::assert_styled(&html, aba_kit::theme::CSS, &[]);
    let html = in_lang(Lang::English, || {
        let state = ThemeState::new(Look::default(), look.into());
        view! { <ThemePicker back="/settings" state own_switch=false /> }.to_html()
    });
    aba_contract::assert_fixture("themes/theme-picker-plain", &html);
    // The section passes the prop on.
    let section = |own_switch: bool| {
        in_lang(Lang::German, || {
            view! { <ThemeSection own_switch /> }.to_html()
        })
    };
    assert!(section(true).contains("Aba-Darstellung überschreiben"));
    assert!(section(true).contains("Alle Aba-Apps teilen diese Darstellung."));
    assert!(!section(false).contains("role=\"switch\""));
}

#[test]
fn the_picker_takes_the_provided_theme_and_its_default() {
    // Nothing picked: the app's default (plum, the system's scheme) is what is pressed.
    let html = in_lang(Lang::English, || {
        provide_context(ThemeState::new(Palette::Plum, ThemeChoice::NONE));
        view! { <ThemePicker back="/" /> }.to_html()
    });
    let pressed = |value: &str| {
        let at = html
            .find(&format!("value=\"{value}\""))
            .unwrap_or_else(|| panic!("no {value} in {html}"));
        let tag = &html[html[..at].rfind('<').unwrap()..];
        tag[..tag.find('>').unwrap()].contains("aria-pressed=\"true\"")
    };
    assert!(pressed("plum") && pressed("system"), "{html}");
    assert!(!pressed("aba") && !pressed("dark"), "{html}");
}

#[test]
fn the_picker_speaks_german_by_default_and_offers_what_it_is_given() {
    let html = in_lang(Lang::German, || {
        let state = ThemeState::new(Look::default(), ThemeChoice::NONE);
        view! {
            <ThemePicker
                back="/einstellungen"
                state
                schemes=vec![Scheme::Light, Scheme::Dark]
                palettes=vec![Palette::Aba, Palette::Contrast]
                palette_label="Farbwelt"
            />
        }
        .to_html()
    });
    let norm = aba_contract::norm(&html);
    for part in [
        "<legend>Modus</legend>",
        "<legend>Farbwelt</legend>",
        ">Hell</button>",
        ">Dunkel</button>",
        "<span>Grün</span>",
        "<span>Hoher Kontrast</span>",
        "name=\"back\" type=\"hidden\" value=\"/einstellungen\"",
    ] {
        assert!(norm.contains(part), "missing {part} in {norm}");
    }
    for absent in ["value=\"system\"", "value=\"ocean\"", "Ember"] {
        assert!(!norm.contains(absent), "{absent} in {norm}");
    }
}

#[test]
fn the_picker_renders_without_a_single_prop() {
    // The ThemeSection renders exactly this.
    let html = in_lang(Lang::English, || view! { <ThemePicker /> }.to_html());
    let norm = aba_contract::norm(&html);
    // Off a browser the way back is the start page and nothing is picked: aba, system.
    assert!(norm.contains("value=\"/\""), "{norm}");
    assert_eq!(norm.matches("aria-pressed=\"true\"").count(), 2, "{norm}");
    aba_contract::assert_csp_clean(&html);
}

#[test]
fn every_fixture_is_compared() {
    aba_contract::assert_every_fixture_tested(
        "themes",
        &[
            "themes/theme-picker",
            "themes/theme-picker-own",
            "themes/theme-picker-plain",
        ],
    );
}

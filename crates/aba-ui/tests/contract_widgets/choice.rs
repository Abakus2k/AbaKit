//! The markup contract of what
//! 0.5.0 adds to the widgets (buttons, chips, badge, rating, radio group, progress
//! and meter): each new state rendered on the host and compared with its fixture in
//! tests/contract/widgets/, as the tests of 0.4 in `contract_widgets.rs` do. Start with
//! `use super::*;` to get `check`, `render`, `text`, `aba_ui::*` and `leptos::prelude::*`.

use super::*;

/// Every fixture of tests/contract/widgets/ this file compares (`widgets/<name>`); the coverage
/// test in `contract_widgets.rs` joins it with the others.
pub(super) const TESTED: &[&str] = &[
    "widgets/button-named",
    "widgets/link-button-named",
    "widgets/link-button-download",
    "widgets/chips-check-options",
    "widgets/chips-radio-options",
    "widgets/badge-title",
    "widgets/badge-breaks",
    "widgets/star-rating-clearable",
    "widgets/radio-group-row",
    "widgets/radio-group-quiet",
    "widgets/progress-warn",
    "widgets/progress-thin",
    "widgets/progress-decorative",
    "widgets/progress-announced",
    "widgets/meter-hidden-label",
];

/// The class an app puts on a chip of its own (`option_class`): the theme has no rule for it.
const APP_CLASS: &str = "struck";

/// `build` in English against the fixture `name`, allowing the app's own chip class.
fn check_with_app_class<V: IntoView + 'static>(name: &str, build: impl FnOnce() -> V) -> String {
    let html = in_lang(Lang::English, || build().to_html());
    aba_contract::assert_csp_clean(&html);
    aba_contract::assert_styled(&html, aba_kit::theme::CSS, &[APP_CLASS]);
    aba_contract::assert_fixture(name, &html);
    html
}

// ---- buttons ---------------------------------------------------------------------------

#[test]
fn a_button_may_have_a_longer_name_than_its_text_and_a_tooltip() {
    check("widgets/button-named", || {
        view! {
            <Button label="Replace" aria_label="Replace Tomato soup" title="Put another dish here" />
        }
    });
    // A name that says the same as the text is no second name; no tooltip without a title.
    let same = render(Lang::English, || {
        view! { <Button label="Replace" aria_label="Replace" /> }
    });
    assert!(
        !same.contains("aria-label") && !same.contains("title"),
        "{same}"
    );
}

#[test]
fn a_link_button_takes_a_name_a_tooltip_and_a_click_that_leaves_no_mark() {
    check("widgets/link-button-named", || {
        view! {
            <LinkButton
                href="/goals/3"
                label="Open"
                kind=ButtonKind::Ghost
                aria_label="Open Run a 10k"
                title="The goal's page"
                on_click=Callback::new(|()| {})
            />
        }
    });
}

#[test]
fn a_link_button_may_save_a_file() {
    check("widgets/link-button-download", || {
        view! {
            <LinkButton href="/pictures/7.png" label="Save image" download="portrait.png" />
        }
    });
}

// ---- chips -----------------------------------------------------------------------------

#[test]
fn check_chips_show_their_legend_and_lock_mark_and_describe_options() {
    check_with_app_class("widgets/chips-check-options", || {
        let on = RwSignal::new(vec![text("whey"), text("pea")]);
        let options = vec![
            (text("whey"), text("Whey")),
            (text("pea"), text("Pea")),
            (text("oat"), text("Oat")),
        ];
        view! {
            <CheckChips
                label="Powders"
                name="powder"
                options=options
                bind=on
                show_label=true
                option_disabled=Callback::new(|v: String| v == "pea")
                option_class=Callback::new(|v: String| {
                    if v == "oat" { APP_CLASS.to_string() } else { String::new() }
                })
                option_title=Callback::new(|v: String| match v.as_str() {
                    "whey" => text("Milk protein"),
                    "pea" => text("Set by the variant"),
                    _ => String::new(),
                })
            />
        }
    });
}

#[test]
fn radio_chips_show_their_legend_and_disable_an_option() {
    check("widgets/chips-radio-options", || {
        let kind = RwSignal::new(text("note"));
        view! {
            <RadioChips
                label="Kind"
                name="kind"
                options=vec![
                    (text("note"), text("Note")),
                    (text("tip"), text("Tip")),
                    (text("photo"), text("Photo")),
                ]
                bind=kind
                show_label=true
                option_disabled=Callback::new(|v: String| v == "tip")
                option_title=Callback::new(|v: String| {
                    if v == "tip" { text("Only for your own recipes") } else { String::new() }
                })
            />
        }
    });
}

#[test]
fn chips_without_the_new_props_render_as_in_0_4() {
    // The legend stays for a screen reader only, no chip is disabled or titled.
    let html = render(Lang::English, || {
        let on = RwSignal::new(vec![text("veg")]);
        view! {
            <CheckChips label="Diet" options=vec![(text("veg"), text("Vegetarian"))] bind=on />
        }
    });
    assert!(
        html.contains(r#"<legend class="sr-only">Diet</legend>"#),
        "{html}"
    );
    assert!(
        !html.contains("title=") && !html.contains("disabled"),
        "{html}"
    );
}

// ---- badge -----------------------------------------------------------------------------

#[test]
fn a_badge_may_have_a_tooltip() {
    check("widgets/badge-title", || {
        view! { <Badge kind=BadgeKind::Info title="Score from 0 to 100">"72"</Badge> }
    });
}

#[test]
fn a_badge_that_may_hold_a_long_word_breaks_it() {
    // 0.5.2: an opt-in for an address, an e-mail or a long tag, which a plain badge cuts.
    check("widgets/badge-breaks", || {
        view! { <Badge breaks=true>"recipes.example.org/bread/long-name-of-a-page"</Badge> }
    });
}

// ---- star rating -----------------------------------------------------------------------

#[test]
fn a_clearable_rating_describes_its_stars_with_how_to_clear_it() {
    check("widgets/star-rating-clearable", || {
        let rating = RwSignal::new(2_u8);
        view! { <StarRating bind=rating name="dish" max=3 clearable=true /> }
    });
    let de = render(Lang::German, || {
        let rating = RwSignal::new(0_u8);
        view! { <StarRating bind=rating clearable=true /> }
    });
    assert!(
        de.contains("Denselben Stern noch einmal wählen, um die Bewertung zu entfernen."),
        "{de}"
    );
    let own = render(Lang::English, || {
        let rating = RwSignal::new(0_u8);
        view! { <StarRating bind=rating clearable=true clear_hint="Tap again to take it back." /> }
    });
    assert!(own.contains("Tap again to take it back."), "{own}");
    let plain = render(Lang::English, || {
        let rating = RwSignal::new(2_u8);
        view! { <StarRating bind=rating /> }
    });
    assert!(!plain.contains("aria-describedby"), "{plain}");
}

// ---- radio group -----------------------------------------------------------------------

#[test]
fn a_radio_group_in_the_row_form_is_a_labelled_row_of_short_choices() {
    check("widgets/radio-group-row", || {
        let mood = RwSignal::new(3_u8);
        view! {
            <RadioGroup
                label="Mood"
                name="mood"
                bind=mood
                row=true
                options=vec![
                    RadioOption::new(1_u8, "1").hint("low"),
                    RadioOption::new(2_u8, "2"),
                    RadioOption::new(3_u8, "3"),
                    RadioOption::new(4_u8, "4"),
                    RadioOption::new(5_u8, "5").hint("high"),
                ]
            />
        }
    });
}

/// The app's class on a radio option in the 0.5.2 fixture: the theme has no rule for it.
const RADIO_APP_CLASS: &str = "marked";

/// The fixture's scale: "–" and 1 to 5, the ends with hints.
fn quiet_scale() -> Vec<RadioOption<String>> {
    vec![
        RadioOption::new(String::new(), "–"),
        RadioOption::new(text("1"), "1").hint("low"),
        RadioOption::new(text("2"), "2"),
        RadioOption::new(text("3"), "3"),
        RadioOption::new(text("4"), "4"),
        RadioOption::new(text("5"), "5").hint("high"),
    ]
}

#[test]
fn a_radio_option_speaks_its_own_words_is_quiet_and_carries_the_apps_class() {
    // 0.5.2: the "no entry" dash of a check-in is read as words, not as a sign, and is not
    // filled like an answer when it is chosen.
    let html = in_lang(Lang::English, || {
        let sleep = RwSignal::new(String::new());
        view! {
            <RadioGroup
                label="Sleep"
                name="sleep"
                bind=sleep
                row=true
                options=quiet_scale()
                option_spoken=Callback::new(|v: String| {
                    if v.is_empty() { text("no entry") } else { String::new() }
                })
                option_quiet=Callback::new(|v: String| v.is_empty())
                option_class=Callback::new(|v: String| {
                    if v == "3" { text(RADIO_APP_CLASS) } else { String::new() }
                })
            />
        }
        .to_html()
    });
    aba_contract::assert_csp_clean(&html);
    aba_contract::assert_styled(&html, aba_kit::theme::CSS, &[RADIO_APP_CLASS]);
    aba_contract::assert_fixture("widgets/radio-group-quiet", &html);
    // Without the three callbacks the options render as in 0.5.1 (the row fixture's form).
    let plain = render(Lang::English, || {
        let sleep = RwSignal::new(String::new());
        view! { <RadioGroup label="Sleep" bind=sleep row=true options=quiet_scale() /> }
    });
    assert!(
        !plain.contains("quiet") && !plain.contains("sr-only") && !plain.contains("aria-hidden"),
        "{plain}"
    );
    // The stacked cards take the same: a quiet option, its words, a blank text is none.
    let stacked = render(Lang::English, || {
        let plan = RwSignal::new(text("light"));
        view! {
            <RadioGroup
                label="Plan"
                bind=plan
                options=vec![
                    RadioOption::new(String::new(), "None yet"),
                    RadioOption::new(text("light"), "Light"),
                ]
                option_spoken=Callback::new(|v: String| {
                    if v.is_empty() { text("No plan chosen yet") } else { text("  ") }
                })
                option_quiet=Callback::new(|v: String| v.is_empty())
            />
        }
    });
    assert!(
        stacked.contains(r#"<label class="radio-card quiet">"#)
            && stacked.contains(r#"<span class="sr-only">No plan chosen yet</span>"#),
        "{stacked}"
    );
    assert_eq!(stacked.matches("aria-hidden").count(), 1, "{stacked}");
    assert_eq!(stacked.matches("sr-only").count(), 1, "{stacked}");
}

#[test]
fn the_quiet_option_has_its_rules_and_forced_colours() {
    let css = aba_kit::theme::CSS;
    for selector in [
        ".radio-card.quiet:has(input:checked)",
        ".radio-group.inline .radio-card.quiet:has(input:checked)",
        ".radio-group.inline .radio-card.quiet:has(input:checked) .radio-card-hint",
    ] {
        assert!(css.contains(selector), "no rule {selector}");
    }
    let forced: String = css
        .split("@media (forced-colors: active)")
        .skip(1)
        .collect();
    assert!(
        forced.contains(".radio-group.inline .radio-card.quiet:has(input:checked)"),
        "no forced-colors rule for the quiet option"
    );
}

// ---- progress and meter ----------------------------------------------------------------

#[test]
fn a_progress_bar_in_the_warn_tone() {
    check("widgets/progress-warn", || {
        view! {
            <ProgressBar
                label="Time"
                value=30.0
                max=30.0
                value_text="Target passed"
                tone=ProgressTone::Warn
            />
        }
    });
}

#[test]
fn a_thin_neutral_progress_bar() {
    check("widgets/progress-thin", || {
        view! {
            <ProgressBar
                label="Time"
                value=12.0
                max=30.0
                value_text="Day 12 of 30"
                tone=ProgressTone::Neutral
                thin=true
            />
        }
    });
}

#[test]
fn a_decorative_progress_bar_is_hidden_from_a_screen_reader() {
    check("widgets/progress-decorative", || {
        view! {
            <ProgressBar label="Milestones" value=2.0 max=5.0 value_text="2 of 5" decorative=true />
        }
    });
    let meter = render(Lang::English, || {
        view! { <Meter label="Milestones" value=2.0 max=5.0 decorative=true /> }
    });
    let row = meter.split('>').next().unwrap_or_default();
    assert!(
        row.starts_with("<div") && row.contains(r#"aria-hidden="true""#),
        "{meter}"
    );
}

#[test]
fn an_announced_progress_bar_reads_out_its_label() {
    check("widgets/progress-announced", || {
        view! {
            <ProgressBar
                label="3 of 11 done"
                value=3.0
                max=11.0
                value_text="3 of 11"
                announce=true
            />
        }
    });
    let meter = render(Lang::English, || {
        view! { <Meter label="Water" value=1.0 max=3.0 announce=true /> }
    });
    assert!(meter.contains(r#"aria-live="polite""#), "{meter}");
}

#[test]
fn a_meter_may_name_itself_for_a_screen_reader_only() {
    check("widgets/meter-hidden-label", || {
        view! { <Meter label="Protein" value=62.0 max=120.0 value_text="62 g" hide_label=true /> }
    });
    let bar = render(Lang::English, || {
        view! { <ProgressBar label="Upload" value=30.0 hide_label=true /> }
    });
    assert!(bar.contains(r#"class="progress-label sr-only""#), "{bar}");
}

#[test]
fn the_new_bar_classes_have_their_rules_and_forced_colours() {
    let css = aba_kit::theme::CSS;
    for selector in [
        ".progress.neutral::-webkit-progress-value",
        ".progress.warn::-webkit-progress-value",
        ".progress.thin {",
        ".radio-group.inline {",
        ".radio-group.inline .radio-card input {",
    ] {
        assert!(css.contains(selector), "no rule {selector}");
    }
    // Each tone keeps a fill in forced colours: the general Highlight rule is weaker than a tone's.
    let forced: String = css
        .split("@media (forced-colors: active)")
        .skip(1)
        .collect();
    for selector in [
        ".progress.neutral::-webkit-progress-value",
        ".progress.warn::-webkit-progress-value",
        ".progress.warn::-moz-progress-bar",
        ".progress.thin",
        ".radio-group.inline .radio-card:has(input:checked)",
    ] {
        assert!(
            forced.contains(selector),
            "no forced-colors rule for {selector}"
        );
    }
}

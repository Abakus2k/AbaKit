//! The markup contract of what 0.7.0 adds to the widgets that show values: a progress bar and a
//! meter whose maximum is a signal, plain chips with a highlighted set, and a disclosure whose
//! count says what it counts. Each state is rendered on the host and compared with its fixture
//! in tests/contract/widgets/ (the maud twins match the same ones). Start with `use super::*;`
//! to get `check`, `render`, `text`, `aba_ui::*` and `leptos::prelude::*`.

use super::*;

/// Every fixture of tests/contract/widgets/ this file compares (`widgets/<name>`); the coverage
/// test in `contract_widgets.rs` joins it with the others.
pub(super) const TESTED: &[&str] = &[
    "widgets/chips-highlighted",
    "widgets/disclosure-count-label",
];

// ---- progress and meter ----------------------------------------------------------------------

#[test]
fn a_progress_bar_takes_its_maximum_from_a_signal() {
    let html = render(Lang::English, || {
        let to_next_level = RwSignal::new(500.0);
        view! { <ProgressBar label="Level 3" value=120.0 max=to_next_level /> }
    });
    assert!(html.contains(r#"max="500""#), "{html}");
    assert!(html.contains(r#"value="120""#), "{html}");
    // 120 of 500 is 24 %: the built-in text reads the signal's value too.
    assert!(html.contains("24\u{a0}%"), "{html}");
    // A derived signal and a plain number are the same to the bar.
    let derived = render(Lang::English, || {
        let level = RwSignal::new(2_u32);
        let to_next = Signal::derive(move || f64::from(level.get()) * 250.0);
        view! { <ProgressBar label="Level" value=100.0 max=to_next /> }
    });
    assert!(derived.contains(r#"max="500""#), "{derived}");
    let plain = render(Lang::English, || {
        view! { <ProgressBar label="Words" value=120.0 max=500.0 value_text="120 of 500" /> }
    });
    assert!(plain.contains(r#"max="500""#), "{plain}");
    // Without a maximum it is still 100.
    let default = render(Lang::English, || {
        view! { <ProgressBar label="Upload" value=30.0 /> }
    });
    assert!(default.contains(r#"max="100""#), "{default}");
}

#[test]
fn a_meter_takes_its_maximum_from_a_signal() {
    let html = render(Lang::English, || {
        let goal = RwSignal::new(120.0);
        view! { <Meter label="Protein" value=62.0 max=goal value_text="62 g" /> }
    });
    assert!(html.contains(r#"max="120""#), "{html}");
    let plain = render(Lang::English, || {
        view! { <Meter label="Protein" value=62.0 max=120.0 /> }
    });
    assert!(plain.contains(r#"max="120""#), "{plain}");
}

// ---- chips -----------------------------------------------------------------------------------

fn muscles() -> Vec<String> {
    vec![text("Chest"), text("Triceps"), text("Shoulders")]
}

#[test]
fn highlighted_chips_stand_out_and_say_so() {
    check("widgets/chips-highlighted", || {
        view! {
            <Chips
                items=muscles()
                label="Muscles"
                highlighted=vec![text("Chest")]
                highlight_label="primary"
            />
        }
    });
}

#[test]
fn the_word_after_a_highlighted_chip_is_built_in_in_both_languages() {
    for (lang, word) in [
        (Lang::English, " highlighted"),
        (Lang::German, " hervorgehoben"),
    ] {
        let html = render(lang, || {
            view! { <Chips items=muscles() highlighted=vec![text("Triceps")] /> }
        });
        assert!(
            html.contains(&format!(r#"Triceps<span class="sr-only">{word}</span>"#)),
            "{lang:?}: {html}"
        );
    }
}

#[test]
fn a_highlighted_text_that_is_not_in_the_list_is_ignored_and_none_is_plain() {
    let html = render(Lang::English, || {
        view! { <Chips items=muscles() highlighted=vec![text("Calves")] /> }
    });
    assert!(
        !html.contains("highlighted") && !html.contains("sr-only"),
        "{html}"
    );
    let plain = render(Lang::English, || view! { <Chips items=muscles() /> });
    assert_eq!(html, plain);
    let empty = render(Lang::English, || {
        let none: Vec<String> = Vec::new();
        view! { <Chips items=none highlighted=vec![text("Chest")] /> }
    });
    assert!(!empty.contains("<li"), "{empty}");
}

// ---- disclosure ------------------------------------------------------------------------------

#[test]
fn a_count_label_gives_the_badge_its_words() {
    check("widgets/disclosure-count-label", || {
        view! {
            <Disclosure title="Filters" count=2_u32 count_label="{n} active filters">
                <p>"Per serving."</p>
            </Disclosure>
        }
    });
}

#[test]
fn a_count_label_follows_the_app_text_in_either_language() {
    let german = render(Lang::German, || {
        view! {
            <Disclosure title="Filter" count=1_u32 count_label="{n} aktiver Filter">
                <p>"x"</p>
            </Disclosure>
        }
    });
    assert!(
        german.contains(
            r#"<span class="badge"><span aria-hidden="true">1</span><span class="sr-only">1 aktiver Filter</span></span>"#
        ),
        "{german}"
    );
    // The text is escaped; a template without {n} is used as it is.
    let odd = render(Lang::English, || {
        view! {
            <Disclosure title="Filters" count=0_u32 count_label="none <on>">
                <p>"x"</p>
            </Disclosure>
        }
    });
    assert!(odd.contains("none &lt;on&gt;"), "{odd}");
    // Without a count there is no badge, label or not; without a label the bare number stays.
    let none = render(Lang::English, || {
        view! {
            <Disclosure title="Filters" count_label="{n} active filters">
                <p>"x"</p>
            </Disclosure>
        }
    });
    assert!(
        !none.contains("badge") && !none.contains("sr-only"),
        "{none}"
    );
}

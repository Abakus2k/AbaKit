//! The sheet's footer and the three-way question (`ChoiceSheet`) rendered to HTML on the host:
//! where the footer sits, what it holds, the safe choice, the busy rule, and the built-in
//! German and English texts. The focus, Escape and the back gesture are tested in the browser
//! (crates/aba-browser-tests/tests/v070_sheets.rs).

use aba_ui::*;
use leptos::prelude::*;

/// Renders `view` as HTML (German, the default).
fn html<V: IntoView + 'static>(view: impl FnOnce() -> V) -> String {
    let owner = Owner::new();
    owner.with(|| view().into_view().to_html().replace("<!>", ""))
}

/// Renders `view` in English.
fn html_en<V: IntoView + 'static>(view: impl FnOnce() -> V) -> String {
    in_lang(Lang::English, || {
        view().into_view().to_html().replace("<!>", "")
    })
}

/// The start tags of the buttons in `markup`, each with the text up to the next tag.
fn buttons(markup: &str) -> Vec<String> {
    markup
        .split("<button")
        .skip(1)
        .map(|rest| {
            let end = rest.find("</button>").expect("a closed button");
            rest[..end].to_string()
        })
        .collect()
}

/// The part of `markup` inside the footer.
fn footer_of(markup: &str) -> &str {
    let start = markup.find("class=\"sheet-foot\"").expect("a footer");
    &markup[start..]
}

#[test]
fn a_sheet_without_a_footer_has_none() {
    let sheet = html_en(|| {
        let open = RwSignal::new(true);
        view! { <Sheet open title="Edit"><p>"Body"</p></Sheet> }
    });
    assert!(!sheet.contains("sheet-foot"), "{sheet}");
}

#[test]
fn a_footer_sits_after_the_body_and_only_while_open() {
    let open_sheet = html_en(|| {
        let open = RwSignal::new(true);
        view! {
            <Sheet
                open
                title="Edit"
                footer=|| view! { <button class="btn primary" type="button">"Save"</button> }
            >
                <p>"Body"</p>
            </Sheet>
        }
    });
    let body = open_sheet.find("class=\"sheet-body\"").expect("the body");
    let foot = open_sheet.find("class=\"sheet-foot\"").expect("the footer");
    assert!(body < foot, "the footer follows the body: {open_sheet}");
    // The footer is not inside the scrolling body.
    let body_end = open_sheet[body..].find("</div>").expect("the body's end") + body;
    assert!(body_end < foot, "{open_sheet}");
    assert!(
        footer_of(&open_sheet)
            .contains(r#"<button type="button" class="btn primary">Save</button>"#),
        "{open_sheet}"
    );
    let closed = html_en(|| {
        let open = RwSignal::new(false);
        view! {
            <Sheet
                open
                title="Edit"
                footer=|| view! { <button class="btn primary" type="button">"Save"</button> }
            >
                <p>"Body"</p>
            </Sheet>
        }
    });
    assert!(
        !closed.contains("Save"),
        "closed: no footer is built: {closed}"
    );
    assert!(!closed.contains("sheet-foot"), "{closed}");
}

fn exit_choices() -> Vec<(Signal<String>, ButtonKind, Callback<()>)> {
    vec![
        (
            "Keep going".into(),
            ButtonKind::Default,
            Callback::new(|_| {}),
        ),
        (
            "Finish now".into(),
            ButtonKind::Primary,
            Callback::new(|_| {}),
        ),
        ("Discard".into(), ButtonKind::Danger, Callback::new(|_| {})),
    ]
}

#[test]
fn a_choice_sheet_asks_in_the_body_and_answers_in_the_footer() {
    let sheet = html_en(|| {
        let open = RwSignal::new(true);
        view! {
            <ChoiceSheet
                open
                title="Leave the session?"
                text="Your sets are kept unless you discard them."
                choices=exit_choices()
            />
        }
    });
    let text_id = {
        let rest = sheet
            .split(" aria-describedby=\"")
            .nth(1)
            .expect("describedby");
        rest.split('"').next().expect("an id").to_string()
    };
    assert!(text_id.starts_with("sheet-text-"), "{sheet}");
    assert!(
        sheet.contains(&format!(
            r#"<div class="sheet-body"><p id="{text_id}">Your sets are kept unless you discard them.</p></div>"#
        )),
        "{sheet}"
    );
    let foot = footer_of(&sheet);
    assert!(foot.contains(r#"class="btn-row choices""#), "{foot}");
    let all = buttons(foot);
    assert_eq!(all.len(), 3, "{foot}");
    // In the order given, each with its look.
    assert!(
        all[0].contains(r#"class="btn""#) && all[0].ends_with(">Keep going"),
        "{all:?}"
    );
    assert!(
        all[1].contains(r#"class="btn primary""#) && all[1].ends_with(">Finish now"),
        "{all:?}"
    );
    assert!(
        all[2].contains(r#"class="btn danger""#) && all[2].ends_with(">Discard"),
        "{all:?}"
    );
    // The first is the safe one: it alone asks for the focus; none is disabled.
    assert!(all[0].contains("autofocus"), "{all:?}");
    assert!(
        !all[1].contains("autofocus") && !all[2].contains("autofocus"),
        "{all:?}"
    );
    assert!(all.iter().all(|b| !b.contains("disabled")), "{all:?}");
}

#[test]
fn the_safe_choice_can_be_another_and_busy_disables_the_others() {
    let sheet = html_en(|| {
        let open = RwSignal::new(true);
        view! {
            <ChoiceSheet
                open
                title="Leave?"
                text="Q"
                choices=exit_choices()
                safe=1
                busy=true
            />
        }
    });
    let all = buttons(footer_of(&sheet));
    assert!(
        all[1].contains("autofocus") && !all[0].contains("autofocus"),
        "{all:?}"
    );
    // Busy: every choice but the safe one is disabled and says so.
    assert!(
        all[0].contains("disabled") && all[0].contains(r#"aria-busy="true""#),
        "{all:?}"
    );
    assert!(
        all[2].contains("disabled") && all[2].contains(r#"aria-busy="true""#),
        "{all:?}"
    );
    assert!(
        !all[1].contains("disabled") && !all[1].contains("aria-busy"),
        "{all:?}"
    );
    // An index past the end falls back to the first choice.
    let past = html_en(|| {
        let open = RwSignal::new(true);
        view! { <ChoiceSheet open title="T" text="Q" choices=exit_choices() safe=7 /> }
    });
    assert!(buttons(footer_of(&past))[0].contains("autofocus"), "{past}");
}

#[test]
fn a_choice_sheet_speaks_german_and_english_for_its_close_button() {
    let make = || {
        let open = RwSignal::new(true);
        view! { <ChoiceSheet open title="T" text="Q" choices=exit_choices() /> }
    };
    let de = html(make);
    assert!(de.contains(r#"aria-label="Schließen""#), "{de}");
    let en = html_en(make);
    assert!(en.contains(r#"aria-label="Close""#), "{en}");
    // An app's own close label wins.
    let own = html_en(|| {
        let open = RwSignal::new(true);
        view! {
            <ChoiceSheet open title="T" text="Q" choices=exit_choices() close_label="Dismiss" />
        }
    });
    assert!(own.contains(r#"aria-label="Dismiss""#), "{own}");
}

#[test]
fn a_closed_choice_sheet_builds_no_choices() {
    let closed = html_en(|| {
        let open = RwSignal::new(false);
        view! { <ChoiceSheet open title="T" text="Q" choices=exit_choices() /> }
    });
    assert!(!closed.contains("Finish now"), "{closed}");
    assert!(!closed.contains("sheet-foot"), "{closed}");
}

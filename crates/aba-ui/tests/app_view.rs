//! The example of docs/testing-an-app.md, "A view as HTML": how an app tests a view by rendering
//! it on the host. The part between the two marks is what the page shows, and the last test keeps
//! them the same.

// -- the example starts --
use aba_ui::{Button, Lang, in_lang};
use leptos::prelude::*;

/// A view of the app.
#[component]
fn Alarm(#[prop(into)] armed: Signal<bool>) -> impl IntoView {
    view! {
        <p>{move || if armed.get() { "Armed" } else { "Off" }}</p>
        <Button label="Arm" disabled=armed />
    }
}

#[test]
fn an_armed_alarm_cannot_be_armed_again() {
    let html = in_lang(Lang::English, || view! { <Alarm armed=true /> }.to_html());
    assert!(html.contains("Armed"), "{html}");
    assert!(
        html.contains("<button") && html.contains("disabled"),
        "{html}"
    );
}
// -- the example ends --

#[test]
fn an_alarm_that_is_off_can_be_armed() {
    let html = in_lang(Lang::English, || view! { <Alarm armed=false /> }.to_html());
    assert!(html.contains("Off"), "{html}");
    assert!(!html.contains("disabled"), "{html}");
}

#[test]
fn the_docs_show_this_example() {
    let lf = |text: &str| text.replace("\r\n", "\n");
    let source = lf(include_str!("app_view.rs"));
    let docs = lf(include_str!("../../../docs/testing-an-app.md"));
    let marked = source
        .split("// -- the example starts --\n")
        .nth(1)
        .and_then(|rest| rest.split("// -- the example ends --").next())
        .expect("the marks");
    assert!(
        docs.contains(&format!("```rust\n{marked}```")),
        "docs/testing-an-app.md shows another example than this file"
    );
}

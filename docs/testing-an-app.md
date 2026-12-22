# Testing an app that uses the kit

Two kinds of test: a view rendered to HTML on the host (fast, no browser), and the built app in
headless Chrome through the kit's harness.

## A view as HTML

Leptos renders a view to HTML only with its `ssr` feature. The kit's widgets do not hand it on:
aba-ui turns it on for its own tests only (a dev-dependency). An app asks for it in a
dev-dependency of its own, which its wasm build does not see:

```toml
[dev-dependencies]
# For the tests that render a view to HTML; the app's own build keeps leptos as above.
leptos = { version = "0.8", features = ["ssr"] }
```

`aba_ui::in_lang` gives the view a reactive owner and a language (without one the kit's texts are
German); `to_html` comes from Leptos' prelude. This example is compiled and run by the kit
(`crates/aba-ui/tests/app_view.rs`, which also checks that this page shows it as it is):

```rust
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
```

What it is good for: the texts, the structure, what is there and what is not for a given state.
Nothing runs that runs in a browser only: no effect, no click, no layout. The HTML holds Leptos'
own `<!>` markers, so compare parts of it, not the whole string.

## The built app in Chrome

The harness is the crate `aba-browser-tests` of the kit's repository, taken on the same tag as the
other kit crates, in a test crate of the app's own (not one its server or wasm build depends on):

```toml
[dependencies]
aba-browser-tests = { git = "https://github.com/Abakus2k/AbaKit", tag = "<the app's kit tag>" }
```

```rust,ignore
use aba_browser_tests::{Session, View};

#[test]
fn the_app_starts_and_its_worker_takes_over() {
    // The folder trunk built; the tests do not build it.
    let mut s = Session::app(concat!(env!("CARGO_MANIFEST_DIR"), "/../web/dist"));
    s.open_page("/", View::phone().lang("en"));
    s.wait_until("navigator.serviceWorker.controller !== null", 20_000);
    s.assert_clean();
}
```

`Session::app(dist)` serves the app's build on 127.0.0.1 under the production security headers,
with aba-kit's `/aba/` routes, and starts a headless Chrome with a scratch profile. A file of
`dist` wins over every route of the test server, so the app's own `/sw.js`,
`/manifest.webmanifest` and `/aba/pwa.js` are the ones it built; a path without a dot that is no
file answers `index.html` (the client's routes), and only what the build does not have comes from
the harness. `Session::new()` with `ABA_GALLERY_DIST` still works as before 0.11.0, with the
harness's own demo of an installable app winning over those three paths. Screenshots (`check_page`,
`screenshot`) go to `$CARGO_TARGET_DIR/aba-screens/`; set it, or they land in the `target` folder of
cargo's checkout of the kit. A test that runs a
server of its own opens any address with `open_url`. The helpers are listed in
[conventions.md](conventions.md), "Browser tests"; `ABA_CHROME` names the browser when it is not
in Chrome's usual place.

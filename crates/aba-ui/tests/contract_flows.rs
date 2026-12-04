//! Owner: W3 (flows). The markup contract of the flows (docs/markup-contract.md, section 3):
//! each flow rendered to HTML on the host (Leptos' `ssr`, in `aba_ui::in_lang`) and compared
//! with its fixture in tests/contract/flows/ by `aba_contract::assert_fixture`; the maud twins
//! of the message pages match the same fixtures. Every rendering is also checked for the CSP
//! (`assert_csp_clean`) and for a rule per class in aba-kit's stylesheet (`assert_styled`).

use aba_ui::*;
use leptos::prelude::*;

/// Classes a flow renders whose rules are another worker's of this wave (W2's notice and
/// empty state): skipped by `assert_styled` only while that partial does not style them yet.
const OTHERS: [&str; 6] = [
    "notice",
    "notice-body",
    "notice-actions",
    "error",
    "empty-title",
    "empty-text",
];

/// The fixture, the CSP and the stylesheet.
#[track_caller]
fn check(fixture: &str, html: &str) {
    aba_contract::assert_fixture(fixture, html);
    aba_contract::assert_csp_clean(html);
    let css = aba_kit::theme::CSS;
    let pending: Vec<&str> = OTHERS
        .into_iter()
        .filter(|class| !aba_contract::styled(css, class))
        .collect();
    aba_contract::assert_styled(html, css, &pending);
}

fn en(view: impl FnOnce() -> String) -> String {
    in_lang(Lang::English, view)
}

// The 0.5.0 wave (docs/conventions.md, section 13): this file belongs to the flows worker; the
// blocks worker's Markdown tests are in tests/contract_flows/blocks.rs (it uses `check` and `en`
// above through `use super::*;`). Keep this line and the module's `TESTED` in the coverage test.
#[path = "contract_flows/blocks.rs"]
mod blocks;

#[test]
fn confirm_inline_before_and_after_the_first_tap() {
    let html = en(|| {
        view! { <ConfirmInline label="Delete" on_confirm=Callback::new(|()| ()) /> }.to_html()
    });
    check("flows/confirm-inline", &html);
    let html = en(|| {
        let armed = RwSignal::new(true);
        view! { <ConfirmInline label="Delete" on_confirm=Callback::new(|()| ()) armed /> }.to_html()
    });
    check("flows/confirm-inline-armed", &html);
}

#[test]
fn message_pages_say_their_kind() {
    for (kind, fixture) in [
        (MessageKind::NotFound, "flows/message-not-found"),
        (MessageKind::Fault, "flows/message-fault"),
        (MessageKind::NoAccess, "flows/message-no-access"),
    ] {
        let html = en(|| view! { <MessagePage kind /> }.to_html());
        check(fixture, &html);
    }
}

#[test]
fn a_message_page_in_german_and_with_its_own_texts() {
    let html = in_lang(Lang::German, || {
        view! { <MessagePage kind=MessageKind::NoAccess /> }.to_html()
    });
    assert!(html.contains("Kein Zugriff"), "{html}");
    assert!(html.contains("Zur Startseite"), "{html}");
    let html = en(|| {
        view! {
            <MessagePage title="Gone" text="The list was closed." href="/lists" link_label="All lists" />
        }
        .to_html()
    });
    let norm = aba_contract::norm(&html);
    assert!(norm.contains("<h1>Gone</h1>"), "{norm}");
    assert!(norm.contains("href=\"/lists\""), "{norm}");
    assert!(norm.contains("<span>All lists</span>"), "{norm}");
}

/// An app's error that knows a missing thing.
#[derive(Clone)]
struct ApiError {
    status: u16,
    message: String,
    details: Vec<String>,
}

impl Failure for ApiError {
    fn message(&self) -> String {
        self.message.clone()
    }
    fn details(&self) -> Vec<String> {
        self.details.clone()
    }
    fn is_not_found(&self) -> bool {
        self.status == 404
    }
}

#[test]
fn the_load_view_shows_each_state() {
    let gone = Load::<u8, ApiError>::Failed(ApiError {
        status: 404,
        message: "gone".into(),
        details: Vec::new(),
    });
    let html = en(|| {
        view! {
            <LoadView load=Signal::stored(gone) let:n>
                <p>{n}</p>
            </LoadView>
        }
        .to_html()
    });
    check("flows/load-not-found", &html);

    let loading = Load::<u8, ApiError>::Loading;
    let html = en(|| {
        view! {
            <LoadView load=Signal::stored(loading) let:n>
                <p>{n}</p>
            </LoadView>
        }
        .to_html()
    });
    check("existing/spinner", &html);

    let failed = Load::<u8, ApiError>::Failed(ApiError {
        status: 500,
        message: "The list could not be loaded.".into(),
        details: vec!["The server did not answer.".into()],
    });
    let html = en(|| {
        view! {
            <LoadView load=Signal::stored(failed) on_retry=Callback::new(|()| ()) let:n>
                <p>{n}</p>
            </LoadView>
        }
        .to_html()
    });
    check("existing/error-box-details-retry", &html);

    let ready = Load::<u8, ApiError>::Ready(7);
    let html = en(|| {
        view! {
            <LoadView load=Signal::stored(ready) let:n>
                <p class="muted">{n}</p>
            </LoadView>
        }
        .to_html()
    });
    assert_eq!(aba_contract::norm(&html), "<p class=\"muted\">7</p>");
}

#[test]
fn the_offline_note_while_offline() {
    let html =
        en(|| view! { <OfflineNote on_retry=Callback::new(|()| ()) offline=true /> }.to_html());
    check("flows/offline-note", &html);
    // Online the region stays, empty.
    let html = en(|| view! { <OfflineNote on_retry=Callback::new(|()| ()) /> }.to_html());
    assert_eq!(
        aba_contract::norm(&html),
        "<div class=\"offline-note\" role=\"status\"></div>"
    );
}

#[test]
fn shortcuts_and_the_key_hint() {
    let html = en(|| {
        let keys = vec![
            Shortcut::key("?", "Show the keys", || true),
            Shortcut::key("n", "New entry", || true),
        ];
        view! { <KeyboardShortcuts shortcuts=keys help=true /> }.to_html()
    });
    check("flows/shortcuts", &html);
    // Without `help` it only listens.
    let html = en(|| {
        let keys = vec![Shortcut::key("n", "New entry", || true)];
        view! { <KeyboardShortcuts shortcuts=keys /> }.to_html()
    });
    assert_eq!(aba_contract::norm(&html), "");
    let html = en(|| {
        let keys = vec![
            (Keys::Digits(1, 4), Signal::from("pick")),
            (Keys::Key("f"), Signal::from("flag")),
        ];
        view! { <KeyHint keys /> }.to_html()
    });
    check("flows/key-hint", &html);
}

#[test]
fn the_editor_and_its_discard_bar() {
    let html = en(|| view! { <DiscardBar on_discard=Callback::new(|()| ()) /> }.to_html());
    check("flows/discard-bar", &html);
    let html = en(|| {
        view! {
            <EditorFrame
                dirty=true
                on_save=Callback::new(|()| ())
                on_discard=Callback::new(|()| ())
            >
                <p>"Fields"</p>
            </EditorFrame>
        }
        .to_html()
    });
    check("flows/editor-dirty", &html);
    // Clean: the form without the bar.
    let html = en(|| {
        view! {
            <EditorFrame
                dirty=false
                on_save=Callback::new(|()| ())
                on_discard=Callback::new(|()| ())
            >
                <p>"Fields"</p>
            </EditorFrame>
        }
        .to_html()
    });
    assert_eq!(
        aba_contract::norm(&html),
        "<form class=\"editor\" novalidate><p>Fields</p></form>"
    );
}

/// A 1 x 1 px PNG.
const DOT: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";

#[test]
fn the_image_picker_empty_and_with_a_picture() {
    let html = en(|| {
        let picture = RwSignal::new(None::<String>);
        view! { <ImagePicker bind=picture /> }.to_html()
    });
    check("flows/image-picker", &html);
    let html = en(|| {
        let picture = RwSignal::new(Some(DOT.to_string()));
        view! { <ImagePicker bind=picture /> }.to_html()
    });
    check("flows/image-picker-chosen", &html);
}

#[test]
fn markdown_shows_raw_html_as_text() {
    let html =
        en(|| view! { <Markdown text="## Steps\n\nMix **well**.\n\n<b>raw</b>" /> }.to_html());
    check("flows/markdown", &html);
    let html = en(|| view! { <Markdown text="Hallo" lang="de" class="intro" /> }.to_html());
    assert_eq!(
        aba_contract::norm(&html),
        "<div class=\"intro md\" lang=\"de\"><p>Hallo</p></div>"
    );
}

#[test]
fn the_settings_sections() {
    let html = en(|| view! { <ThemeSection /> }.to_html());
    check("flows/settings-theme", &html);

    let html = en(|| {
        let lang = RwSignal::new(Lang::English);
        view! { <LanguageSection bind=lang /> }.to_html()
    });
    check("flows/settings-language", &html);
    // The choice is W1's segmented control: each language named in itself, English pressed.
    let norm = aba_contract::norm(&html);
    assert!(norm.contains("class=\"segmented\""), "{norm}");
    assert!(
        norm.contains("Deutsch") && norm.contains("English"),
        "{norm}"
    );
    let english = norm.find(">English<").expect("the English button");
    let button = norm[..english].rfind("<button").expect("its start tag");
    assert!(
        norm[button..english].contains("aria-pressed=\"true\""),
        "{norm}"
    );

    let html = en(|| {
        view! {
            <DataSection on_export=Callback::new(|()| ()) on_import=Callback::new(|_: ImportedFile| ()) />
        }
        .to_html()
    });
    check("flows/settings-data", &html);

    let html = en(|| view! { <AboutSection version="0.4.0" build_id="9ed6619" /> }.to_html());
    check("flows/settings-about", &html);
}

#[test]
fn delete_everything_before_and_after_the_first_confirmation() {
    let html = en(|| {
        view! {
            <DeleteEverything
                on_delete=Callback::new(|()| ())
                safety_copy=SafetyCopy::now(|| Ok(()))
            />
        }
        .to_html()
    });
    check("flows/settings-delete", &html);
    // The second confirmation is a sheet: closed, so its body is not built.
    let norm = aba_contract::norm(&html);
    assert!(norm.contains("<dialog"), "{norm}");
    assert!(!norm.contains("DELETE"), "{norm}");

    let html = en(|| {
        let step = RwSignal::new(DeleteStep::Asked);
        view! {
            <DeleteEverything
                on_delete=Callback::new(|()| ())
                safety_copy=SafetyCopy::now(|| Ok(()))
                step
            />
        }
        .to_html()
    });
    check("flows/settings-delete-armed", &html);

    // Without a safety copy there is no choice to make.
    let html = en(|| view! { <DeleteEverything on_delete=Callback::new(|()| ()) /> }.to_html());
    let norm = aba_contract::norm(&html);
    assert!(!norm.contains("check-line"), "{norm}");
    assert!(norm.contains("Delete everything"), "{norm}");
}

#[test]
fn every_flow_text_follows_the_language() {
    let html = in_lang(Lang::German, || {
        view! {
            <DeleteEverything
                on_delete=Callback::new(|()| ())
                safety_copy=SafetyCopy::now(|| Ok(()))
            />
            <OfflineNote on_retry=Callback::new(|()| ()) offline=true />
            <DiscardBar on_discard=Callback::new(|()| ()) />
        }
        .to_html()
    });
    for german in [
        "Alles löschen",
        "Vorher eine Sicherungskopie herunterladen",
        "Jetzt versuchen",
        "Ungespeicherte Änderungen",
        "Verwerfen",
        "Speichern",
    ] {
        assert!(html.contains(german), "{german} missing: {html}");
    }
}

#[test]
fn every_fixture_is_compared() {
    let tested: Vec<&str> = TESTED.iter().chain(blocks::TESTED).copied().collect();
    aba_contract::assert_every_fixture_tested("flows", &tested);
}

/// The fixtures the tests of this file compare; the blocks worker's module lists its own.
const TESTED: &[&str] = &[
    "flows/confirm-inline",
    "flows/confirm-inline-armed",
    "flows/discard-bar",
    "flows/editor-dirty",
    "flows/image-picker",
    "flows/image-picker-chosen",
    "flows/key-hint",
    "flows/load-not-found",
    "flows/markdown",
    "flows/message-fault",
    "flows/message-no-access",
    "flows/message-not-found",
    "flows/offline-note",
    "flows/settings-about",
    "flows/settings-data",
    "flows/settings-delete",
    "flows/settings-delete-armed",
    "flows/settings-language",
    "flows/settings-theme",
    "flows/shortcuts",
];

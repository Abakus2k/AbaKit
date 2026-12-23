//! The markup contract of the flows (docs/markup-contract.md, section 3):
//! each flow rendered to HTML on the host (Leptos' `ssr`, in `aba_ui::in_lang`) and compared
//! with its fixture in tests/contract/flows/ by `aba_contract::assert_fixture`; the maud twins
//! of the message pages match the same fixtures. Every rendering is also checked for the CSP
//! (`assert_csp_clean`) and for a rule per class in aba-kit's stylesheet (`assert_styled`).

use aba_ui::*;
use leptos::prelude::*;

/// Classes a flow renders whose rules are another area's (the notice and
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

// This file holds the flows' tests; the Markdown tests are in tests/contract_flows/blocks.rs (it uses `check` and `en`
// above through `use super::*;`). Keep this line and the module's `TESTED` in the coverage test.
#[path = "contract_flows/blocks.rs"]
mod blocks;
// 0.13.0: the offline line of the app frame, its start, a page one screen high.
#[path = "contract_flows/v0130_frame.rs"]
mod v0130_frame;
// 0.13.0: the settings section of the usage log, and the names of a row and a sheet.
#[path = "contract_flows/v0130_uilog.rs"]
mod v0130_uilog;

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
    let html = en(|| {
        let picture = RwSignal::new(Some(DOT.to_string()));
        view! { <ImagePicker bind=picture fit=PreviewFit::Contain /> }.to_html()
    });
    check("flows/image-picker-contain", &html);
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
    // The choice is the segmented control: each language named in itself, English pressed.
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
fn delete_everything_takes_the_apps_copy_for_the_checkbox_and_the_second_sheet() {
    // 0.9.0: `safety_copy_label` and `second_text`; the defaults are the built-in texts.
    let own = en(|| {
        let step = RwSignal::new(DeleteStep::Typing);
        view! {
            <DeleteEverything
                on_delete=Callback::new(|()| ())
                safety_copy=SafetyCopy::now(|| Ok(()))
                safety_copy_label="Save a backup of my plans first"
                second_text="Every plan goes for good."
                step
            />
        }
        .to_html()
    });
    let norm = aba_contract::norm(&own);
    assert!(norm.contains("Save a backup of my plans first"), "{norm}");
    assert!(!norm.contains("Download a safety copy first"), "{norm}");
    assert!(norm.contains("Every plan goes for good."), "{norm}");
    assert!(!norm.contains("There is no way back."), "{norm}");
    let builtin = en(|| {
        let step = RwSignal::new(DeleteStep::Typing);
        view! {
            <DeleteEverything
                on_delete=Callback::new(|()| ())
                safety_copy=SafetyCopy::now(|| Ok(()))
                step
            />
        }
        .to_html()
    });
    let norm = aba_contract::norm(&builtin);
    assert!(norm.contains("Download a safety copy first"), "{norm}");
    assert!(
        norm.contains("Type DELETE to delete every entry. There is no way back."),
        "{norm}"
    );
    // The label is the checkbox's own: without a safety copy there is no line to label.
    let none = en(|| {
        view! { <DeleteEverything on_delete=Callback::new(|()| ()) safety_copy_label="Nope" /> }
            .to_html()
    });
    assert!(!aba_contract::norm(&none).contains("Nope"));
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

// ---- 0.5.0 (flows) ----------------------------------------------------------------

/// The drawing of `which` (its first path), to tell an icon in a rendering.
fn drawn(which: Icon) -> String {
    format!("d=\"{}\"", which.paths()[0])
}

#[test]
fn a_message_page_with_a_second_way_out() {
    let html = en(|| {
        view! {
            <MessagePage
                kind=MessageKind::NoAccess
                secondary_href="/today"
                secondary_label="Back to today"
            />
        }
        .to_html()
    });
    check("flows/message-secondary", &html);
}

#[test]
fn a_message_page_that_is_the_start_page_itself() {
    let html = en(|| {
        view! {
            <MessagePage
                kind=MessageKind::NotFound
                icon=Icon::Info
                title="Personal data is off"
                text="This server keeps no personal data."
                no_home=true
                extra=|| view! { <p class="hint">"The app on the phone keeps every entry."</p> }
            />
        }
        .to_html()
    });
    check("flows/message-no-home-extra", &html);
    // The icon is the one asked for, not the kind's magnifier.
    assert!(html.contains(&drawn(Icon::Info)), "{html}");
    assert!(!html.contains(&drawn(Icon::Search)), "{html}");
    // Without a home link but with a second one or actions, the row stays.
    let html = en(|| {
        view! { <MessagePage no_home=true secondary_href="/" secondary_label="Overview" /> }
            .to_html()
    });
    let norm = aba_contract::norm(&html);
    assert!(
        norm.contains(
            "<div class=\"btn-row\"><a class=\"btn\" href=\"/\"><span>Overview</span></a></div>"
        ),
        "{norm}"
    );
    assert!(!norm.contains("primary"), "{norm}");
}

/// An error of another of the app's crates: it has no `Failure` impl (the orphan rule).
#[derive(Clone)]
struct ForeignError {
    status: u16,
}

#[test]
fn the_load_view_with_its_own_retry_text_and_actions() {
    let failed = Load::<u8, String>::Failed("The list could not be loaded.".into());
    let html = en(|| {
        view! {
            <LoadView
                load=Signal::stored(failed)
                on_retry=Callback::new(|()| ())
                retry_label="Reload the page"
                actions=|| view! { <a class="btn ghost" href="/lists"><span>"All lists"</span></a> }
                let:n
            >
                <p>{n}</p>
            </LoadView>
        }
        .to_html()
    });
    check("flows/load-failed-actions", &html);

    let gone = Load::<u8, ForeignError>::Failed(ForeignError { status: 404 });
    let html = en(|| {
        let load = described(Signal::stored(gone), |e: &ForeignError| {
            Described::new(format!("status {}", e.status)).with_not_found(e.status == 404)
        });
        view! {
            <LoadView
                load
                actions=|| view! { <a class="btn ghost" href="/lists"><span>"All lists"</span></a> }
                let:n
            >
                <p>{n}</p>
            </LoadView>
        }
        .to_html()
    });
    check("flows/load-not-found-actions", &html);

    // A described error that is not "not there": the error box with its line.
    let broken = Load::<u8, ForeignError>::Failed(ForeignError { status: 500 });
    let html = en(|| {
        let load = described(Signal::stored(broken), |e: &ForeignError| {
            Described::new(format!("status {}", e.status)).with_details(["The server said no."])
        });
        view! {
            <LoadView load let:n>
                <p>{n}</p>
            </LoadView>
        }
        .to_html()
    });
    let norm = aba_contract::norm(&html);
    assert!(norm.contains("<span>status 500</span>"), "{norm}");
    assert!(norm.contains("<li>The server said no.</li>"), "{norm}");
}

#[test]
fn settings_sections_take_classes_hidden_and_options() {
    let line = || view! { <p>"Every device keeps its own copy."</p> };
    let html = en(|| view! { <SettingsSection title="Sync">{line()}</SettingsSection> }.to_html());
    check("flows/settings-section", &html);

    let html = en(|| {
        view! {
            <SettingsSection title="Sync" class="wide" hidden=true>
                {line()}
            </SettingsSection>
        }
        .to_html()
    });
    // `wide` is the app's layout class, styled by the app.
    aba_contract::assert_fixture("flows/settings-section-hidden", &html);
    aba_contract::assert_csp_clean(&html);
    aba_contract::assert_styled(&html, aba_kit::theme::CSS, &["wide"]);

    let html = en(|| {
        view! {
            <DataSection on_export=Callback::new(|()| ()) on_import=Callback::new(|_: ImportedFile| ())>
                <p class="hint">"An import adds to what is here."</p>
            </DataSection>
        }
        .to_html()
    });
    check("flows/settings-data-options", &html);
}

/// The line and the warning of a test app whose data lives on its own server.
const SERVER_LINE: &str = "Your entries live on the server, which keeps a copy every night. A new device loads them from there.";

#[test]
fn a_data_section_without_export_and_import() {
    // An app whose data lives on its own server (0.5.3): heading, line and children only.
    let html = en(|| {
        view! {
            <DataSection text=SERVER_LINE>
                <p class="note">"Delete everything below also deletes the server's copy."</p>
            </DataSection>
        }
        .to_html()
    });
    check("flows/settings-data-server", &html);
    let norm = aba_contract::norm(&html);
    assert!(
        !norm.contains("btn-row") && !norm.contains("type=\"file\""),
        "{norm}"
    );

    // One of them alone: its own button, never the other.
    let export_only = aba_contract::norm(&en(|| {
        view! { <DataSection on_export=Callback::new(|()| ()) /> }.to_html()
    }));
    assert!(
        export_only.contains("<div class=\"btn-row\"><button class=\"btn\" type=\"button\">")
            && export_only.contains("<span>Export</span>")
            && !export_only.contains("file-btn")
            && !export_only.contains("type=\"file\""),
        "{export_only}"
    );
    let import_only = aba_contract::norm(&en(|| {
        view! { <DataSection on_import=Callback::new(|_: ImportedFile| ()) /> }.to_html()
    }));
    assert!(
        import_only.contains("<div class=\"btn-row\"><label class=\"btn file-btn\">")
            && import_only.contains("<span>Import</span>")
            && import_only.contains("type=\"file\"")
            && !import_only.contains("<span>Export</span>"),
        "{import_only}"
    );
    aba_contract::assert_csp_clean(&export_only);
    aba_contract::assert_csp_clean(&import_only);
    // Such an app's DeleteEverything takes no safety_copy: no copy is offered (the test above).
}

#[test]
fn an_editor_with_its_own_save_shows_the_bar_only_when_asking() {
    let html = en(|| {
        view! {
            <EditorFrame
                dirty=true
                bar_when=BarWhen::Asking
                on_save=Callback::new(|()| ())
                on_discard=Callback::new(|()| ())
            >
                <p>"Fields"</p>
            </EditorFrame>
        }
        .to_html()
    });
    check("flows/editor-asking-quiet", &html);
}

#[test]
fn the_image_picker_with_a_camera_and_busy() {
    let html = en(|| {
        let picture = RwSignal::new(None::<String>);
        view! { <ImagePicker bind=picture capture=CameraSide::Environment /> }.to_html()
    });
    check("flows/image-picker-capture", &html);
    // The fixture leaves the drawings open ({{*}}): the camera button draws the camera, the
    // choose button the picture (0.5.0 shipped once with the picture on both).
    let drawn = |which: aba_ui::icon::Icon| {
        aba_contract::norm(&en(move || aba_ui::icon::icon(which).to_html()))
    };
    let norm = aba_contract::norm(&html);
    for (which, label) in [
        (aba_ui::icon::Icon::Image, "Choose a picture"),
        (aba_ui::icon::Icon::Camera, "Take a photo"),
    ] {
        let button = format!(
            "<label class=\"btn file-btn\">{}<span>{label}</span>",
            drawn(which)
        );
        assert!(norm.contains(&button), "{which:?} on {label}: {norm}");
    }
    let html = en(|| {
        let picture = RwSignal::new(Some(DOT.to_string()));
        view! { <ImagePicker bind=picture busy=true /> }.to_html()
    });
    check("flows/image-picker-busy", &html);
    // Without a preview of its own the markup is the same: only the reading differs.
    let with = en(|| view! { <ImagePicker bind=RwSignal::new(None::<String>) /> }.to_html());
    let without =
        en(|| view! { <ImagePicker bind=RwSignal::new(None::<String>) preview=false /> }.to_html());
    assert_eq!(aba_contract::norm(&with), aba_contract::norm(&without));
    // The camera button speaks German too.
    let html = in_lang(Lang::German, || {
        view! { <ImagePicker bind=RwSignal::new(None::<String>) capture=CameraSide::User /> }
            .to_html()
    });
    assert!(
        html.contains("Foto aufnehmen") && html.contains("capture=\"user\""),
        "{html}"
    );
}

/// The app frame of a test app.
fn frame(full_screen: bool) -> String {
    en(move || {
        let nav = vec![NavLink::new("/", "Start"), NavLink::new("/chat", "Chat")];
        view! {
            <AppFrame app="Planner" nav path="/chat" lang=Lang::English full_screen>
                <p>"A chat"</p>
            </AppFrame>
        }
        .to_html()
    })
}

#[test]
fn the_app_frame_in_full_screen() {
    check("flows/app-frame-full-screen", &frame(true));
    let norm = aba_contract::norm(&frame(false));
    assert!(norm.contains("<div class=\"shell\">"), "{norm}");
    assert!(!norm.contains("full-screen"), "{norm}");
}

#[test]
fn the_app_frame_shows_toasts_made_before_it() {
    // A service set up before the frame shows a toast through the toasts it provided.
    let html = en(|| {
        provide_context(Toasts::new());
        let service = use_toasts();
        service.info("Synced.");
        let nav = vec![NavLink::new("/", "Start")];
        view! {
            <AppFrame app="Planner" nav path="/" lang=Lang::English>
                <p>"Start"</p>
            </AppFrame>
        }
        .to_html()
    });
    let norm = aba_contract::norm(&html);
    let area = norm.find("class=\"toasts\"").expect("the toast area");
    assert!(norm[area..].contains("Synced."), "{norm}");
    // The app's own toasts (the prop) still win.
    let html = en(|| {
        provide_context(Toasts::new());
        use_toasts().info("From the context.");
        let own = Toasts::new();
        own.info("Its own.");
        let nav = vec![NavLink::new("/", "Start")];
        view! {
            <AppFrame app="Planner" nav path="/" lang=Lang::English toasts=own>
                <p>"Start"</p>
            </AppFrame>
        }
        .to_html()
    });
    assert!(
        html.contains("Its own.") && !html.contains("From the context."),
        "{html}"
    );
}

#[test]
fn every_fixture_is_compared() {
    let tested: Vec<&str> = TESTED
        .iter()
        .chain(blocks::TESTED)
        .chain(v0130_frame::TESTED)
        .chain(v0130_uilog::TESTED)
        .copied()
        .collect();
    aba_contract::assert_every_fixture_tested("flows", &tested);
}

/// The fixtures the tests of this file compare; the blocks module lists its own.
const TESTED: &[&str] = &[
    "flows/confirm-inline",
    "flows/confirm-inline-armed",
    "flows/discard-bar",
    "flows/sheet-pager",
    "flows/editor-dirty",
    "flows/image-picker",
    "flows/image-picker-chosen",
    "flows/image-picker-contain",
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
    // 0.5.0
    "flows/app-frame-full-screen",
    "flows/editor-asking-quiet",
    "flows/image-picker-busy",
    "flows/image-picker-capture",
    "flows/load-failed-actions",
    "flows/load-not-found-actions",
    "flows/message-no-home-extra",
    "flows/message-secondary",
    "flows/settings-data-options",
    "flows/settings-section",
    "flows/settings-section-hidden",
    // 0.5.3
    "flows/settings-data-server",
];

// ---- 0.8.0: the sheet's pager ---------------------------------------------------------------

#[test]
fn a_sheet_that_pages_has_arrows_and_a_position() {
    let html = en(|| {
        let open = RwSignal::new(true);
        view! {
            <Sheet
                open
                title="Leek"
                on_prev=Callback::new(|()| ())
                on_next=Callback::new(|()| ())
                has_next=true
                position="3 of 40"
            >
                <p>"Body"</p>
            </Sheet>
        }
        .to_html()
    });
    check("flows/sheet-pager", &html);
    // Without a pager the markup is the old one: no arrows, no extra class, no live region.
    let plain = en(|| {
        let open = RwSignal::new(true);
        view! { <Sheet open title="Leek"><p>"Body"</p></Sheet> }.to_html()
    });
    assert!(
        !plain.contains("sheet-pager")
            && !plain.contains("sheet-paged")
            && !plain.contains("status"),
        "{plain}"
    );
    // German arrows.
    let german = in_lang(Lang::German, || {
        let open = RwSignal::new(true);
        view! {
            <Sheet open title="Lauch" on_next=Callback::new(|()| ()) has_next=true position="1 von 2">
                <p>"Text"</p>
            </Sheet>
        }
        .to_html()
    });
    assert!(german.contains(r#"aria-label="Vorheriger""#), "{german}");
    assert!(german.contains(r#"aria-label="Nächster""#), "{german}");
}

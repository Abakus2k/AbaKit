//! The gallery pages of the flows: one page per flow (the app frame as a bare
//! page with its own shell; settings, confirm inline, editor and discard bar, load view, message
//! pages, offline note, shortcuts, image picker, Markdown, debounce), every state in a `state`
//! section. A "live" state works as in an app and writes what happened into the page
//! (`data-*` attributes and a log list), which the browser tests read.
//!
//! The demo's own words are a text table of its own (`demo`), as an app has one.
//!
//! 0.5.0 (flows): the app frame in full screen and with toasts made before it (two
//! bare pages), and new states on the pages of the message page (a second way out, a start page
//! without one), the load view (its own retry text and actions, an error described without
//! `Failure`), the offline note (retry on visible, a retry timer), the settings (a hidden
//! section, the import's options, a download that tells a refusal), the editor (its own Save and
//! Cancel) and the image picker (the camera button, busy, no preview of its own).
//!
//! 0.5.3: the settings' data section of an app whose data lives on its own server (no export,
//! no import, the app's own warning; its delete everything without a safety copy).

use std::time::Duration;

use aba_core::theme::Palette;
use aba_ui::*;
use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_query_map};

use super::{Frame, PageDef, state};

mod demo {
    aba_ui::strings! {
        /// The words of the gallery's demo app: its own texts, as an app has them.
        Demo {
            app: "Gallery app", "Galerie-App";
            start: "Start", "Start";
            lists: "Lists", "Listen";
            settings: "Settings", "Einstellungen";
            frame_text: "The frame of an app: its navigation, the title of the tab, the language of the page and the toasts.", "Der Rahmen einer App: ihre Navigation, der Titel des Tabs, die Sprache der Seite und die Meldungen.";
            show_toast: "Show a toast", "Meldung zeigen";
            saved: "Saved.", "Gespeichert.";
            to_gallery: "To the flows", "Zu den Abläufen";
            other_frame: "To the page with another frame", "Zur Seite mit einem anderen Rahmen";
            delete: "Delete", "Löschen";
            remove: "Remove", "Entfernen";
            row: "Row {n}", "Zeile {n}";
            entries: "Entries: {n}", "Einträge: {n}";
            refill: "Fill again", "Neu füllen";
            note: "Note", "Notiz";
            edit_in_sheet: "Edit in a sheet", "In einem Blatt bearbeiten";
            edit: "Edit", "Bearbeiten";
            load: "Load", "Laden";
            three_entries: "Three entries are here.", "Drei Einträge sind da.";
            list_failed: "The list could not be loaded.", "Die Liste ließ sich nicht laden.";
            no_answer: "The server did not answer.", "Der Server hat nicht geantwortet.";
            new_entry: "New entry", "Neuer Eintrag";
            pick: "pick", "wählen";
            flag: "flag", "markieren";
            show_keys: "Show the keys", "Tasten zeigen";
            go_on: "go on", "weiter";
            a_field: "A field (keys are typing here)", "Ein Feld (hier sind Tasten Tippen)";
            a_button: "A button", "Ein Knopf";
            keys_on: "Keys on", "Tasten an";
            search: "Search", "Suche";
            ask: "Ask", "Fragen";
            gone_title: "This list is gone", "Diese Liste gibt es nicht mehr";
            gone_text: "It was closed by its owner.", "Ihr Besitzer hat sie geschlossen.";
            all_lists: "All lists", "Alle Listen";
            disk_full: "the disk is full", "der Speicher ist voll";
            back_to_today: "Back to today", "Zurück zu heute";
            off_title: "Personal data is off", "Persönliche Daten sind aus";
            off_text: "This server keeps no personal data.", "Dieser Server speichert keine persönlichen Daten.";
            off_more: "The app on the phone keeps every entry.", "Die App auf dem Handy behält jeden Eintrag.";
            reload_page: "Reload the page", "Seite neu laden";
            server_unreachable: "Server unreachable", "Server nicht erreichbar";
            hide_section: "Hide the section", "Abschnitt verbergen";
            sync: "Sync", "Abgleich";
            sync_text: "Every device keeps its own copy.", "Jedes Gerät behält seine eigene Kopie.";
            sync_now: "Sync now", "Jetzt abgleichen";
            synced: "Synced.", "Abgeglichen.";
            import_as: "Import as", "Importieren als";
            merge: "Add to what is here", "Zum Vorhandenen hinzufügen";
            replace: "Replace everything", "Alles ersetzen";
            download: "Download", "Herunterladen";
            refused: "The browser refused the download.", "Der Browser hat den Download abgelehnt.";
            cancel: "Cancel", "Abbrechen";
            save: "Save", "Speichern";
            busy: "Busy", "Beschäftigt";
            full_screen: "Full screen", "Vollbild";
            chat: "Chat", "Chat";
            message_n: "Message {n}", "Nachricht {n}";
            write: "Write a message", "Nachricht schreiben";
            send: "Send", "Senden";
            field_n: "Field {n}", "Feld {n}";
            on_server: "Your entries live on the server, which keeps a copy every night. A new device loads them from there.", "Deine Einträge liegen auf dem Server, der jede Nacht eine Kopie behält. Ein neues Gerät lädt sie von dort.";
            server_warning: "Delete everything below also deletes the server's copy.", "Alles löschen weiter unten löscht auch die Kopie auf dem Server.";
            server_wipe: "Deletes every entry on the server and on every device. This cannot be undone.", "Löscht jeden Eintrag auf dem Server und auf jedem Gerät. Das lässt sich nicht rückgängig machen.";
        }
    }
}

/// A word of the demo in the gallery's language.
fn say(pick: fn(&'static demo::Demo) -> &'static str) -> Signal<String> {
    let lang = use_lang();
    Signal::derive(move || {
        let table = match lang.get() {
            Lang::German => &demo::DE,
            Lang::English => &demo::EN,
        };
        pick(table).to_string()
    })
}

/// A word of the demo with `{n}` filled in.
fn say_n(pick: fn(&'static demo::Demo) -> &'static str, n: Signal<usize>) -> Signal<String> {
    let word = say(pick);
    Signal::derive(move || fill(&word.get(), &[("n", &n.get().to_string())]))
}

/// A 1 x 1 px PNG.
const DOT: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";

/// The Markdown of the fixture.
const MD_BASIC: &str = "## Steps\n\nMix **well**.\n\n<b>raw</b>";

/// Markdown with every block the theme styles, raw HTML and an unsafe link.
const MD_RICH: &str = "# A heading\n\nA paragraph with *emphasis*, `code` and a [link](https://example.org). A [bad link](javascript:alert(1)) stays text.\n\n- one\n- two\n  - two and a half\n\n1. first\n2. second\n\n> A quote of a few words.\n\n```\nfn main() {\n    println!(\"hello\");\n}\n```\n\n| Item | Count |\n|---|---:|\n| Flour | 500 |\n| Eggs | 3 |\n\n<script>alert(1)</script>\n\n---\n\n~~old~~ new, and a VeryLongWordWithoutAnyBreakThatMustNotWidenThePageAtAllOnAPhone.";

/// A decision table: a column of conditions and eight one-letter columns, wider than a phone.
const MD_DECISION: &str = "| Condition | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |\n|---|---|---|---|---|---|---|---|---|\n| The reader is signed in | T | T | T | T | F | F | F | F |\n| The page is public | T | T | F | F | T | T | F | F |\n| Result | X | X | X | - | X | X | - | - |";

pub fn pages() -> Vec<PageDef> {
    vec![
        PageDef {
            slug: "app-frame",
            title: "App frame",
            about: "Language, toasts, shell, title, html lang, focus after a navigation.",
            frame: Frame::Bare,
            view: app_frame,
        },
        PageDef {
            slug: "app-frame-own-title",
            title: "App frame without a title",
            about: "The page names the document itself; the frame leaves its title alone.",
            frame: Frame::Bare,
            view: app_frame_own_title,
        },
        PageDef {
            slug: "app-frame-full-screen",
            title: "App frame in full screen",
            about: "A view with its own composer: no tab bar on a phone, no document scroll.",
            frame: Frame::Bare,
            view: app_frame_full_screen,
        },
        PageDef {
            slug: "app-frame-toasts",
            title: "App frame with toasts made before it",
            about: "A service set up before the frame shows its toasts in the frame's area.",
            frame: Frame::Bare,
            view: app_frame_toasts,
        },
        PageDef {
            slug: "settings",
            title: "Settings sections",
            about: "Theme, language, data, delete everything (two confirmations), about.",
            frame: Frame::Gallery,
            view: settings,
        },
        PageDef {
            slug: "sheet-pager",
            title: "Sheet with a pager",
            about: "A sheet that steps through the items of a list: arrows, keys and a swipe (0.8.0).",
            frame: Frame::Gallery,
            view: sheet_pager,
        },
        PageDef {
            slug: "confirm-inline",
            title: "Confirm inline",
            about: "A button that asks \"Sure?\" in place.",
            frame: Frame::Gallery,
            view: confirm_inline,
        },
        PageDef {
            slug: "editor",
            title: "Editor frame and discard bar",
            about: "The unsaved-changes guard: links, the back gesture, closing the tab.",
            frame: Frame::Gallery,
            view: editor,
        },
        PageDef {
            slug: "editor-long",
            title: "A long editor in the app frame",
            about: "0.5.2: twenty fields above the tab bar; once one changes, a control that gets the focus ends above the discard bar too.",
            frame: Frame::Bare,
            view: editor_long,
        },
        PageDef {
            slug: "load-view",
            title: "Load view",
            about: "Loading, error with retry, not found, the content.",
            frame: Frame::Gallery,
            view: load_view,
        },
        PageDef {
            slug: "message-page",
            title: "Message pages",
            about: "Not found, fault, no access.",
            frame: Frame::Gallery,
            view: message_page,
        },
        PageDef {
            slug: "offline-note",
            title: "Offline note",
            about: "Offline, with a retry when the connection is back.",
            frame: Frame::Gallery,
            view: offline_note,
        },
        PageDef {
            slug: "shortcuts",
            title: "Keyboard shortcuts",
            about: "Keys of a screen, the list of keys and the key hint.",
            frame: Frame::Gallery,
            view: shortcuts,
        },
        PageDef {
            slug: "image-picker",
            title: "Image picker",
            about: "A picture with its preview (a data: URL).",
            frame: Frame::Gallery,
            view: image_picker,
        },
        PageDef {
            slug: "markdown",
            title: "Markdown",
            about: "A Markdown block; raw HTML is shown as text.",
            frame: Frame::Gallery,
            view: markdown,
        },
        PageDef {
            slug: "debounce",
            title: "Debounce",
            about: "A value that follows after a quiet time; the last of a burst.",
            frame: Frame::Gallery,
            view: debounce_page,
        },
    ]
}

/// The tab named in a path's query (`?tab=lists`); `start` without one.
fn tab_of(path: &str) -> &str {
    path.split_once('?')
        .and_then(|(_, query)| query.split('&').find_map(|kv| kv.strip_prefix("tab=")))
        .unwrap_or("start")
}

/// The demo's rule for the current entry: the same tab.
fn same_tab(href: &str, path: &str) -> bool {
    tab_of(href) == tab_of(path)
}

/// The page inside the demo app's frame (a component of its own, so it runs inside the frame
/// and finds its toasts).
#[component]
fn FrameContent(tab: Signal<String>, title: Signal<String>) -> impl IntoView {
    let toasts = use_toasts();
    let saved = say(|d| d.saved);
    view! {
        <Page>
            <h1 data-tab=move || tab.get()>{move || title.get()}</h1>
            <p>{say(|d| d.frame_text)}</p>
            <div class="btn-row">
                <button
                    class="btn"
                    type="button"
                    data-action="toast"
                    on:click=move |_| {
                        toasts.info(saved.get_untracked());
                    }
                >
                    {say(|d| d.show_toast)}
                </button>
                <a class="btn" href="/flows">
                    {say(|d| d.to_gallery)}
                </a>
                <a class="btn" href="/flows/app-frame-own-title" data-action="other-frame">
                    {say(|d| d.other_frame)}
                </a>
            </div>
        </Page>
    }
}

/// A button that shows a toast (inside a frame, which provides the toasts).
#[component]
fn ShowToast() -> impl IntoView {
    let toasts = use_toasts();
    let saved = say(|d| d.saved);
    view! {
        <div class="btn-row">
            <button
                class="btn"
                type="button"
                data-action="toast"
                on:click=move |_| {
                    toasts.info(saved.get_untracked());
                }
            >
                {say(|d| d.show_toast)}
            </button>
        </div>
    }
}

fn app_frame() -> AnyView {
    let location = use_location();
    let query = use_query_map();
    let tab = Signal::derive(move || {
        query
            .read()
            .get("tab")
            .unwrap_or_else(|| "start".to_string())
    });
    let path = Signal::derive(move || format!("{}?tab={}", location.pathname.get(), tab.get()));
    let (start, lists, settings) = (say(|d| d.start), say(|d| d.lists), say(|d| d.settings));
    let nav = vec![
        NavLink::new("/flows/app-frame?tab=start", start),
        NavLink::new("/flows/app-frame?tab=lists", lists),
        NavLink::new("/flows/app-frame?tab=settings", settings),
    ];
    let title = Signal::derive(move || match tab.get().as_str() {
        "lists" => lists.get(),
        "settings" => settings.get(),
        _ => start.get(),
    });
    view! {
        <AppFrame
            app=say(|d| d.app)
            nav=nav
            path
            lang=use_lang()
            title
            current=same_tab
            palette=Palette::Ocean
        >
            <FrameContent tab title />
        </AppFrame>
    }
    .into_any()
}

/// The title the page without a frame title gives the document itself.
const OWN_TITLE: &str = "A title of the page's own";

/// The app frame without `title`: the page names the document itself (here while it is built,
/// as a page that sets its title in its body does), and the frame must leave that alone.
fn app_frame_own_title() -> AnyView {
    if let Some(document) = web_sys::window().and_then(|w| w.document()) {
        document.set_title(OWN_TITLE);
    }
    let location = use_location();
    // No entry is the current one here, so the frame has no label to name the document with.
    let nav = vec![NavLink::new("/flows/app-frame-start", say(|d| d.start))];
    view! {
        <AppFrame
            app=say(|d| d.app)
            nav=nav
            path=Signal::derive(move || location.pathname.get())
            lang=use_lang()
            palette=Palette::Ocean
        >
            <Page>
                <h1>{OWN_TITLE}</h1>
                <p>{say(|d| d.frame_text)}</p>
                <div class="btn-row">
                    <a class="btn" href="/flows/app-frame" data-action="other-frame">
                        {say(|d| d.other_frame)}
                    </a>
                </div>
                <ShowToast />
            </Page>
        </AppFrame>
    }
    .into_any()
}

/// The app frame in full-screen mode: a chat with its own composer at the end. The switch turns
/// the mode off and on (the class on the shell follows).
fn app_frame_full_screen() -> AnyView {
    let location = use_location();
    let full = RwSignal::new(true);
    let nav = vec![
        NavLink::new("/flows/app-frame-full-screen", say(|d| d.chat)),
        NavLink::new("/flows/app-frame", say(|d| d.start)),
    ];
    let messages = (1..=40_usize)
        .map(|n| view! { <li>{say_n(|d| d.message_n, Signal::stored(n))}</li> })
        .collect_view();
    view! {
        <AppFrame
            app=say(|d| d.app)
            nav=nav
            path=Signal::derive(move || location.pathname.get())
            lang=use_lang()
            title=say(|d| d.chat)
            palette=Palette::Ocean
            full_screen=full
        >
            <Page>
                <h1>{say(|d| d.chat)}</h1>
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        data-action="full-screen"
                        aria-pressed=move || full.get().to_string()
                        on:click=move |_| full.update(|f| *f = !*f)
                    >
                        {say(|d| d.full_screen)}
                    </button>
                </div>
                <ul data-messages="40">{messages}</ul>
                <form on:submit=|ev| ev.prevent_default()>
                    <div class="field-group">
                        <label class="field" for="composer">
                            {say(|d| d.write)}
                        </label>
                        <input id="composer" class="input" type="text" />
                    </div>
                    <div class="btn-row">
                        <button class="btn primary" type="submit">
                            {say(|d| d.send)}
                        </button>
                    </div>
                </form>
            </Page>
        </AppFrame>
    }
    .into_any()
}

/// A service of the demo app that is set up before the frame and shows toasts.
#[derive(Clone, Copy)]
struct SyncService {
    toasts: Toasts,
    runs: RwSignal<u32>,
}

impl SyncService {
    fn sync(self, done: String) {
        self.runs.update(|n| *n += 1);
        self.toasts.info(done);
    }
}

/// The page inside the frame of `app_frame_toasts`: it reaches the service, not the toasts.
#[component]
fn ToastsContent() -> impl IntoView {
    let service = expect_context::<SyncService>();
    let synced = say(|d| d.synced);
    view! {
        <Page>
            <h1>{say(|d| d.sync)}</h1>
            <div class="btn-row">
                <button
                    class="btn"
                    type="button"
                    data-action="sync"
                    data-runs=move || service.runs.get().to_string()
                    on:click=move |_| service.sync(synced.get_untracked())
                >
                    {say(|d| d.sync_now)}
                </button>
            </div>
        </Page>
    }
}

/// The app's toasts made before the frame: a service set up next to them uses them, and the
/// frame shows them in its area.
fn app_frame_toasts() -> AnyView {
    provide_context(Toasts::new());
    provide_context(SyncService {
        toasts: use_toasts(),
        runs: RwSignal::new(0),
    });
    let location = use_location();
    let nav = vec![NavLink::new("/flows/app-frame-toasts", say(|d| d.sync))];
    view! {
        <AppFrame
            app=say(|d| d.app)
            nav=nav
            path=Signal::derive(move || location.pathname.get())
            lang=use_lang()
            title=say(|d| d.sync)
            palette=Palette::Ocean
        >
            <ToastsContent />
        </AppFrame>
    }
    .into_any()
}

/// How the demo's import goes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ImportMode {
    Merge,
    Replace,
}

impl ImportMode {
    fn code(self) -> &'static str {
        match self {
            ImportMode::Merge => "merge",
            ImportMode::Replace => "replace",
        }
    }
}

fn settings() -> AnyView {
    let lang = RwSignal::new(use_lang().get_untracked());
    let log = RwSignal::new(Vec::<String>::new());
    let push = move |line: &str| log.update(|l| l.push(line.to_string()));
    let entries = RwSignal::new(3_usize);
    let wiped_log = RwSignal::new(Vec::<String>::new());
    let copy = SafetyCopy::now(move || {
        wiped_log.update(|l| l.push("safety copy".to_string()));
        Ok(())
    });
    let wipe = Callback::new(move |()| {
        wiped_log.update(|l| l.push("wiped".to_string()));
        entries.set(0);
    });
    let failing_entries = RwSignal::new(3_usize);
    let disk_full = say(|d| d.disk_full);
    let failing_copy = SafetyCopy::now(move || Err(disk_full.get_untracked()));
    // A safety copy that waits a second, as an export fetched from the server does.
    let slow_entries = RwSignal::new(3_usize);
    let slow_log = RwSignal::new(Vec::<String>::new());
    let slow_copy = SafetyCopy::new(move || {
        slow_log.update(|l| l.push("copy started".to_string()));
        async move {
            wait_ms(1_000).await;
            slow_log.try_update(|l| l.push("safety copy".to_string()));
            Ok(())
        }
    });
    let slow_wipe = Callback::new(move |()| {
        slow_log.update(|l| l.push("wiped".to_string()));
        slow_entries.set(0);
    });
    let export = Callback::new(move |()| {
        push("export");
        download_text(
            "gallery-export.json",
            "application/json",
            "{\"entries\":[\"one\",\"two\",\"three\"]}",
        );
    });
    let import = Callback::new(move |file: ImportedFile| {
        push(&format!("import {} {}", file.name, file.text.len()));
    });
    let entries_text = say_n(|d| d.entries, entries.into());
    let failing_text = say_n(|d| d.entries, failing_entries.into());
    // 0.5.0: a section the app hides, the import's options, a download that tells a refusal.
    let section_hidden = RwSignal::new(false);
    let mode = RwSignal::new(ImportMode::Merge);
    let imports = RwSignal::new(Vec::<String>::new());
    let import_with_mode = Callback::new(move |file: ImportedFile| {
        let line = format!("{} {}", mode.get_untracked().code(), file.name);
        imports.update(|l| l.push(line));
    });
    let mode_options = vec![
        (ImportMode::Merge, say(|d| d.merge)),
        (ImportMode::Replace, say(|d| d.replace)),
    ];
    let downloaded = RwSignal::new(String::new());
    let refused = say(|d| d.refused);
    view! {
        {state("theme", view! { <ThemeSection /> })}
        {state(
            "language",
            view! {
                <LanguageSection bind=lang />
                <p class="muted" data-chosen=move || lang.get().code()>
                    {move || lang.get().name()}
                </p>
            },
        )}
        {state(
            "data",
            view! {
                <DataSection on_export=export on_import=import />
                <ul data-log="data">
                    {move || log.get().into_iter().map(|l| view! { <li>{l}</li> }).collect_view()}
                </ul>
            },
        )}
        {state(
            "about",
            view! { <AboutSection version=env!("CARGO_PKG_VERSION") build_id="gallery" /> },
        )}
        {state(
            "delete-everything",
            view! {
                <p data-entries=move || entries.get().to_string()>{entries_text}</p>
                <DeleteEverything on_delete=wipe safety_copy=copy />
                <ol data-log="delete">
                    {move || {
                        wiped_log.get().into_iter().map(|l| view! { <li>{l}</li> }).collect_view()
                    }}
                </ol>
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        data-action="refill"
                        on:click=move |_| {
                            entries.set(3);
                            wiped_log.set(Vec::new());
                        }
                    >
                        {say(|d| d.refill)}
                    </button>
                </div>
            },
        )}
        {state(
            "delete-everything-armed",
            view! {
                <DeleteEverything
                    on_delete=Callback::new(|()| ())
                    safety_copy=SafetyCopy::now(|| Ok(()))
                    step=RwSignal::new(DeleteStep::Asked)
                />
            },
        )}
        {state(
            "delete-everything-no-copy",
            view! { <DeleteEverything on_delete=Callback::new(|()| ()) /> },
        )}
        {state(
            "delete-everything-copy-fails",
            view! {
                <p data-entries=move || failing_entries.get().to_string()>{failing_text}</p>
                <DeleteEverything
                    on_delete=Callback::new(move |()| failing_entries.set(0))
                    safety_copy=failing_copy
                />
            },
        )}
        {state(
            "delete-everything-slow-copy",
            view! {
                <p data-entries=move || slow_entries.get().to_string()>
                    {say_n(|d| d.entries, slow_entries.into())}
                </p>
                <DeleteEverything on_delete=slow_wipe safety_copy=slow_copy />
                <ol data-log="delete">
                    {move || {
                        slow_log.get().into_iter().map(|l| view! { <li>{l}</li> }).collect_view()
                    }}
                </ol>
            },
        )}
        {state(
            "section-hidden",
            view! {
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        data-action="hide-section"
                        aria-pressed=move || section_hidden.get().to_string()
                        on:click=move |_| section_hidden.update(|h| *h = !*h)
                    >
                        {say(|d| d.hide_section)}
                    </button>
                </div>
                <SettingsSection title=say(|d| d.sync) class="gallery-section" hidden=section_hidden>
                    <p>{say(|d| d.sync_text)}</p>
                </SettingsSection>
            },
        )}
        {state(
            "data-options",
            view! {
                <DataSection on_export=Callback::new(|()| ()) on_import=import_with_mode>
                    <Segmented label=say(|d| d.import_as) options=mode_options value=mode />
                </DataSection>
                <ul data-log="import">
                    {move || imports.get().into_iter().map(|l| view! { <li>{l}</li> }).collect_view()}
                </ul>
            },
        )}
        {state(
            "data-on-server",
            view! {
                <DataSection text=say(|d| d.on_server)>
                    <p class="note">{say(|d| d.server_warning)}</p>
                </DataSection>
                <DeleteEverything on_delete=Callback::new(|()| ()) text=say(|d| d.server_wipe) />
            },
        )}
        {state(
            "download",
            view! {
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        data-action="download"
                        on:click=move |_| {
                            let offered = try_download_text(
                                "gallery-note.txt",
                                "text/plain",
                                "A note.",
                            );
                            downloaded.set(if offered { "offered" } else { "refused" }.to_string());
                        }
                    >
                        {say(|d| d.download)}
                    </button>
                </div>
                <p data-download=move || downloaded.get()>
                    {move || (downloaded.get() == "refused").then(|| refused.get())}
                </p>
            },
        )}
    }
    .into_any()
}

/// A future that finishes after `ms` milliseconds (a timer of the page).
fn wait_ms(ms: u64) -> impl std::future::Future<Output = ()> {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::task::{Poll, Waker};
    let state = Rc::new(RefCell::new((false, None::<Waker>)));
    let timer = Rc::clone(&state);
    set_timeout(
        move || {
            let mut s = timer.borrow_mut();
            s.0 = true;
            if let Some(waker) = s.1.take() {
                waker.wake();
            }
        },
        Duration::from_millis(ms),
    );
    std::future::poll_fn(move |cx| {
        let mut s = state.borrow_mut();
        if s.0 {
            Poll::Ready(())
        } else {
            s.1 = Some(cx.waker().clone());
            Poll::Pending
        }
    })
}

fn confirm_inline() -> AnyView {
    let confirmed = RwSignal::new(0_usize);
    let rows = RwSignal::new(vec![1_usize, 2, 3]);
    let delete = say(|d| d.delete);
    let remove = say(|d| d.remove);
    let row_word = say(|d| d.row);
    view! {
        {state(
            "idle",
            view! {
                <p data-count=move || confirmed.get().to_string()>
                    <ConfirmInline
                        label=delete
                        on_confirm=Callback::new(move |()| confirmed.update(|n| *n += 1))
                    />
                </p>
            },
        )}
        {state(
            "armed",
            view! {
                <ConfirmInline
                    label=delete
                    on_confirm=Callback::new(|()| ())
                    armed=RwSignal::new(true)
                />
            },
        )}
        {state(
            "in-a-list",
            view! {
                <ul data-rows=move || rows.get().len().to_string()>
                    <For each=move || rows.get() key=|n| *n let:n>
                        <li data-row=n.to_string()>
                            <span>{move || fill(&row_word.get(), &[("n", &n.to_string())])}</span>
                            " "
                            <ConfirmInline
                                label=remove
                                on_confirm=Callback::new(move |()| rows.update(|r| r.retain(|x| *x != n)))
                            />
                        </li>
                    </For>
                </ul>
            },
        )}
    }
    .into_any()
}

/// A text field of the demo editors (the field markup of the theme).
#[component]
fn NoteField(draft: RwSignal<String>, #[prop(into)] label: Signal<String>) -> impl IntoView {
    let id = aba_ui::uid("note");
    view! {
        <div class="field-group">
            <label class="field" for=id.clone()>
                {move || label.get()}
            </label>
            <input
                id=id
                class="input"
                type="text"
                prop:value=move || draft.get()
                on:input=move |ev| draft.set(event_target_value(&ev))
            />
        </div>
    }
}

fn editor() -> AnyView {
    let saved = RwSignal::new("A first note".to_string());
    let draft = RwSignal::new(saved.get_untracked());
    let log = RwSignal::new(Vec::<String>::new());
    let dirty = Signal::derive(move || draft.get() != saved.get());
    let on_save = Callback::new(move |()| {
        saved.set(draft.get_untracked());
        log.update(|l| l.push("saved".into()));
    });
    let on_discard = Callback::new(move |()| {
        draft.set(saved.get_untracked());
        log.update(|l| l.push("discarded".into()));
    });
    // The editor in a sheet: its own note.
    let open = RwSignal::new(false);
    let sheet_saved = RwSignal::new("In a sheet".to_string());
    let sheet_draft = RwSignal::new(sheet_saved.get_untracked());
    let sheet_dirty = Signal::derive(move || sheet_draft.get() != sheet_saved.get());
    let note = say(|d| d.note);
    // A form with its own Save and Cancel: the bar shows only once a way out was held back.
    let own_saved = RwSignal::new("Own buttons".to_string());
    let own_draft = RwSignal::new(own_saved.get_untracked());
    let own_dirty = Signal::derive(move || own_draft.get() != own_saved.get());
    let own_log = RwSignal::new(Vec::<String>::new());
    view! {
        {state(
            "own-save",
            view! {
                <EditorFrame
                    dirty=own_dirty
                    bar_when=BarWhen::Asking
                    on_save=Callback::new(move |()| {
                        own_saved.set(own_draft.get_untracked());
                        own_log.update(|l| l.push("saved".into()));
                    })
                    on_discard=Callback::new(move |()| {
                        own_draft.set(own_saved.get_untracked());
                        own_log.update(|l| l.push("discarded".into()));
                    })
                >
                    <NoteField draft=own_draft label=note />
                    <div class="btn-row">
                        <button
                            class="btn"
                            type="button"
                            data-action="own-cancel"
                            on:click=move |_| own_draft.set(own_saved.get_untracked())
                        >
                            {say(|d| d.cancel)}
                        </button>
                        <button class="btn primary" type="submit" data-action="own-save">
                            {say(|d| d.save)}
                        </button>
                    </div>
                </EditorFrame>
                <p data-own-saved=move || own_saved.get()>
                    <a href="/flows/debounce" data-leave="own">
                        "Debounce"
                    </a>
                </p>
                <ul data-log="own">
                    {move || own_log.get().into_iter().map(|l| view! { <li>{l}</li> }).collect_view()}
                </ul>
            },
        )}
        {state(
            "editor",
            view! {
                <EditorFrame dirty on_save on_discard>
                    <NoteField draft label=note />
                </EditorFrame>
                <p data-saved=move || saved.get()>
                    <a href="/flows/markdown" data-leave="1">
                        "Markdown"
                    </a>
                </p>
                <ul data-log="editor">
                    {move || log.get().into_iter().map(|l| view! { <li>{l}</li> }).collect_view()}
                </ul>
            },
        )}
        {state("discard-bar", view! { <DiscardBar on_discard=Callback::new(|()| ()) /> })}
        {state(
            "discard-bar-asking",
            view! { <DiscardBar on_discard=Callback::new(|()| ()) asking=true /> },
        )}
        {state(
            "in-a-sheet",
            view! {
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        data-action="open-sheet"
                        on:click=move |_| open.set(true)
                    >
                        {say(|d| d.edit_in_sheet)}
                    </button>
                </div>
                <p data-sheet-saved=move || sheet_saved.get()></p>
                <Sheet open title=say(|d| d.edit) back_closes=true>
                    <EditorFrame
                        dirty=sheet_dirty
                        on_save=Callback::new(move |()| {
                            sheet_saved.set(sheet_draft.get_untracked());
                            open.set(false);
                        })
                        on_discard=Callback::new(move |()| {
                            sheet_draft.set(sheet_saved.get_untracked());
                        })
                    >
                        <NoteField draft=sheet_draft label=note />
                    </EditorFrame>
                </Sheet>
            },
        )}
    }
    .into_any()
}

/// The number of fields of the long editor.
const LONG_EDITOR_FIELDS: usize = 20;

/// A long editor inside the app frame (0.5.2): twenty fields, the tab bar under them on a phone,
/// and once one changes the discard bar sticking above the tab bar. Every control that gets the
/// focus must end above both (the theme's scroll padding with the bar's `--discard-h`).
fn editor_long() -> AnyView {
    let location = use_location();
    let query = use_query_map();
    // The tabs stay on this page (another page with a frame of its own would replace the frame).
    let tab = Signal::derive(move || {
        query
            .read()
            .get("tab")
            .unwrap_or_else(|| "start".to_string())
    });
    let path = Signal::derive(move || format!("{}?tab={}", location.pathname.get(), tab.get()));
    let nav = vec![
        NavLink::new("/flows/editor-long?tab=start", say(|d| d.edit)),
        NavLink::new("/flows/editor-long?tab=lists", say(|d| d.lists)),
        NavLink::new("/flows/editor-long?tab=settings", say(|d| d.settings)),
    ];
    let drafts: Vec<RwSignal<String>> = (0..LONG_EDITOR_FIELDS)
        .map(|_| RwSignal::new(String::new()))
        .collect();
    let saved = RwSignal::new(0_u32);
    let all = StoredValue::new(drafts.clone());
    let dirty =
        Signal::derive(move || all.with_value(|drafts| drafts.iter().any(|d| !d.get().is_empty())));
    let clear = move || all.with_value(|drafts| drafts.iter().for_each(|d| d.set(String::new())));
    let on_save = Callback::new(move |()| {
        clear();
        saved.update(|n| *n += 1);
    });
    let on_discard = Callback::new(move |()| clear());
    let fields = drafts
        .into_iter()
        .enumerate()
        .map(|(at, draft)| {
            view! { <NoteField draft label=say_n(|d| d.field_n, Signal::stored(at + 1)) /> }
        })
        .collect_view();
    view! {
        <AppFrame
            app=say(|d| d.app)
            nav=nav
            path
            lang=use_lang()
            current=same_tab
            palette=Palette::Ocean
        >
            <Page>
                <h1>{say(|d| d.edit)}</h1>
                <EditorFrame dirty on_save on_discard class="fields">
                    {fields}
                </EditorFrame>
                <p data-saved=move || saved.get().to_string()>{say(|d| d.frame_text)}</p>
            </Page>
        </AppFrame>
    }
    .into_any()
}

/// The demo's error: a 404 is "not there".
#[derive(Clone)]
struct DemoError {
    status: u16,
    message: String,
}

impl Failure for DemoError {
    fn message(&self) -> String {
        self.message.clone()
    }
    fn details(&self) -> Vec<String> {
        vec![self.status.to_string()]
    }
    fn is_not_found(&self) -> bool {
        self.status == 404
    }
}

/// An error of "another crate" of the demo: no `Failure` impl, only a status.
#[derive(Clone)]
struct ForeignError {
    status: u16,
}

fn load_view() -> AnyView {
    let failed_text = say(|d| d.list_failed);
    let ready_text = say(|d| d.three_entries);
    let all_lists = say(|d| d.all_lists);
    let to_lists = move || {
        view! {
            <a class="btn ghost" href="/flows/message-page">
                <span>{all_lists}</span>
            </a>
        }
    };
    let foreign = Signal::stored(Load::<String, ForeignError>::Failed(ForeignError {
        status: 503,
    }));
    let foreign_gone = Signal::stored(Load::<String, ForeignError>::Failed(ForeignError {
        status: 404,
    }));
    let describe = move |e: &ForeignError| {
        Described::new(failed_text.get())
            .with_details([format!("HTTP {}", e.status)])
            .with_not_found(e.status == 404)
    };
    let failed = Signal::derive(move || Load::<String, String>::Failed(failed_text.get()));
    let gone = Signal::stored(Load::<String, DemoError>::Failed(DemoError {
        status: 404,
        message: String::new(),
    }));
    let ready = Signal::derive(move || Load::<String, String>::Ready(ready_text.get()));
    let loading = Signal::stored(Load::<String, String>::Loading);
    // Live: the first try fails, the retry works.
    let live = RwSignal::new(Load::<String, DemoError>::Ready(String::new()));
    let tries = RwSignal::new(0_u32);
    let start = move || {
        live.set(Load::Loading);
        let attempt = tries.get_untracked() + 1;
        tries.set(attempt);
        set_timeout(
            move || {
                let next = if attempt == 1 {
                    Load::Failed(DemoError {
                        status: 503,
                        message: failed_text.get_untracked(),
                    })
                } else {
                    Load::Ready(ready_text.get_untracked())
                };
                live.try_set(next);
            },
            Duration::from_millis(300),
        );
    };
    view! {
        {state(
            "loading",
            view! {
                <LoadView load=loading let:t>
                    <p>{t}</p>
                </LoadView>
            },
        )}
        {state(
            "failed",
            view! {
                <LoadView load=failed on_retry=Callback::new(|()| ()) let:t>
                    <p>{t}</p>
                </LoadView>
            },
        )}
        {state(
            "not-found",
            view! {
                <LoadView load=gone let:t>
                    <p>{t}</p>
                </LoadView>
            },
        )}
        {state(
            "ready",
            view! {
                <LoadView load=ready let:t>
                    <p>{t}</p>
                </LoadView>
            },
        )}
        {state(
            "live",
            view! {
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        data-action="load"
                        on:click=move |_| start()
                    >
                        {say(|d| d.load)}
                    </button>
                </div>
                <div data-tries=move || tries.get().to_string()>
                    <LoadView load=live on_retry=Callback::new(move |()| start()) let:t>
                        <p data-ready="1">{t}</p>
                    </LoadView>
                </div>
            },
        )}
        {state(
            "failed-actions",
            view! {
                <LoadView
                    load=failed
                    on_retry=Callback::new(|()| ())
                    retry_label=say(|d| d.reload_page)
                    actions=to_lists
                    let:t
                >
                    <p>{t}</p>
                </LoadView>
            },
        )}
        {state(
            "not-found-actions",
            view! {
                <LoadView load=gone actions=to_lists let:t>
                    <p>{t}</p>
                </LoadView>
            },
        )}
        {state(
            "described",
            view! {
                <LoadView load=described(foreign, describe) on_retry=Callback::new(|()| ()) let:t>
                    <p>{t}</p>
                </LoadView>
            },
        )}
        {state(
            "described-not-found",
            view! {
                <LoadView load=described(foreign_gone, describe) let:t>
                    <p>{t}</p>
                </LoadView>
            },
        )}
    }
    .into_any()
}

fn message_page() -> AnyView {
    let more = say(|d| d.off_more);
    view! {
        {state(
            "secondary",
            view! {
                <MessagePage
                    kind=MessageKind::NoAccess
                    secondary_href="/flows"
                    secondary_label=say(|d| d.back_to_today)
                />
            },
        )}
        {state(
            "no-home-extra",
            view! {
                <MessagePage
                    kind=MessageKind::NotFound
                    icon=Icon::Info
                    title=say(|d| d.off_title)
                    text=say(|d| d.off_text)
                    no_home=true
                    extra=move || view! { <p class="hint">{more}</p> }
                />
            },
        )}
        {state("not-found", view! { <MessagePage kind=MessageKind::NotFound /> })}
        {state("fault", view! { <MessagePage kind=MessageKind::Fault /> })}
        {state("no-access", view! { <MessagePage kind=MessageKind::NoAccess /> })}
        {state(
            "own-texts",
            view! {
                <MessagePage
                    title=say(|d| d.gone_title)
                    text=say(|d| d.gone_text)
                    href="/flows"
                    link_label=say(|d| d.all_lists)
                />
            },
        )}
    }
    .into_any()
}

fn offline_note() -> AnyView {
    let retries = RwSignal::new(0_u32);
    let visible_retries = RwSignal::new(0_u32);
    let timer_retries = RwSignal::new(0_u32);
    let unreachable = RwSignal::new(false);
    view! {
        {state(
            "retry-on-visible",
            view! {
                <div data-retries=move || visible_retries.get().to_string()>
                    <OfflineNote
                        on_retry=Callback::new(move |()| visible_retries.update(|n| *n += 1))
                        retry_on_visible=true
                    />
                </div>
            },
        )}
        {state(
            "retry-timer",
            view! {
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        data-action="unreachable"
                        aria-pressed=move || unreachable.get().to_string()
                        on:click=move |_| unreachable.update(|u| *u = !*u)
                    >
                        {say(|d| d.server_unreachable)}
                    </button>
                </div>
                <div data-retries=move || timer_retries.get().to_string()>
                    <OfflineNote
                        on_retry=Callback::new(move |()| timer_retries.update(|n| *n += 1))
                        offline=unreachable
                        retry_every_ms=300
                    />
                </div>
            },
        )}
        {state(
            "offline",
            view! { <OfflineNote on_retry=Callback::new(|()| ()) offline=true /> },
        )}
        {state(
            "live",
            view! {
                <div data-retries=move || retries.get().to_string()>
                    <OfflineNote on_retry=Callback::new(move |()| retries.update(|n| *n += 1)) />
                </div>
            },
        )}
    }
    .into_any()
}

fn shortcuts() -> AnyView {
    let count = RwSignal::new(0_usize);
    let picked = RwSignal::new(None::<usize>);
    let went = RwSignal::new(0_usize);
    let presses = RwSignal::new(0_usize);
    let help = RwSignal::new(false);
    let typed = RwSignal::new(String::new());
    // The app's setting that switches the one-key shortcuts off.
    let keys_on = RwSignal::new(true);
    let (new_entry, pick, flag, show_keys, go_on) = (
        say(|d| d.new_entry),
        say(|d| d.pick),
        say(|d| d.flag),
        say(|d| d.show_keys),
        say(|d| d.go_on),
    );
    let live = vec![
        Shortcut::key("n", new_entry, move || {
            count.update(|n| *n += 1);
            true
        }),
        Shortcut::digits(1, 3, pick, move |i| {
            picked.set(Some(i));
            true
        }),
        Shortcut::key("?", show_keys, move || {
            help.update(|h| *h = !*h);
            true
        }),
        Shortcut::go(go_on, move || {
            went.update(|n| *n += 1);
            true
        }),
    ];
    let still = vec![
        Shortcut::key("?", show_keys, || false),
        Shortcut::key("n", new_entry, || false),
        Shortcut::digits(1, 4, pick, |_| false),
        Shortcut::go(go_on, || false),
    ];
    let hint = vec![(Keys::Digits(1, 4), pick), (Keys::Key("f"), flag)];
    view! {
        {state("help", view! { <KeyboardShortcuts shortcuts=still help=true /> })}
        {state("key-hint", view! { <KeyHint keys=hint /> })}
        {state(
            "live",
            view! {
                <div
                    data-count=move || count.get().to_string()
                    data-picked=move || picked.get().map(|i| i.to_string()).unwrap_or_default()
                    data-went=move || went.get().to_string()
                    data-presses=move || presses.get().to_string()
                >
                    <KeyboardShortcuts shortcuts=live help enabled=keys_on />
                    <div class="field-group">
                        <label class="field" for="shortcut-field">
                            {say(|d| d.a_field)}
                        </label>
                        <input
                            id="shortcut-field"
                            class="input"
                            type="text"
                            prop:value=move || typed.get()
                            on:input=move |ev| typed.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="btn-row">
                        <button
                            class="btn"
                            type="button"
                            data-action="press"
                            on:click=move |_| presses.update(|n| *n += 1)
                        >
                            {say(|d| d.a_button)}
                        </button>
                        <button
                            class="btn"
                            type="button"
                            data-action="keys"
                            aria-pressed=move || keys_on.get().to_string()
                            on:click=move |_| keys_on.update(|k| *k = !*k)
                        >
                            {say(|d| d.keys_on)}
                        </button>
                    </div>
                </div>
            },
        )}
    }
    .into_any()
}

fn image_picker() -> AnyView {
    let live = RwSignal::new(None::<String>);
    let file_name = RwSignal::new(String::new());
    let small = RwSignal::new(None::<String>);
    let captured = RwSignal::new(None::<String>);
    let busy = RwSignal::new(true);
    let uploaded = RwSignal::new(None::<String>);
    let uploaded_name = RwSignal::new(String::new());
    let uploads = RwSignal::new(0_u32);
    let uploading = RwSignal::new(false);
    view! {
        {state("empty", view! { <ImagePicker bind=RwSignal::new(None::<String>) /> })}
        {state("chosen", view! { <ImagePicker bind=RwSignal::new(Some(DOT.to_string())) /> })}
        {state(
            "live",
            view! {
                <div
                    data-picked=move || live.get().map(|u| u.len().to_string()).unwrap_or_default()
                    data-file=move || file_name.get()
                >
                    <ImagePicker
                        bind=live
                        on_file=Callback::new(move |f: web_sys::File| file_name.set(f.name()))
                    />
                </div>
            },
        )}
        {state("small-limit", view! { <ImagePicker bind=small max_bytes=64 /> })}
        {state(
            "capture",
            view! {
                <div data-picked=move || {
                    captured.get().map(|u| u.len().to_string()).unwrap_or_default()
                }>
                    <ImagePicker bind=captured capture=CameraSide::Environment />
                </div>
            },
        )}
        {state(
            "busy",
            view! {
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        data-action="busy"
                        aria-pressed=move || busy.get().to_string()
                        on:click=move |_| busy.update(|b| *b = !*b)
                    >
                        {say(|d| d.busy)}
                    </button>
                </div>
                <ImagePicker bind=RwSignal::new(Some(DOT.to_string())) busy />
            },
        )}
        {state(
            "no-preview",
            view! {
                <div data-file=move || uploaded_name.get() data-uploads=move || uploads.get().to_string()>
                    <ImagePicker
                        bind=uploaded
                        preview=false
                        busy=uploading
                        capture=CameraSide::User
                        on_file=Callback::new(move |f: web_sys::File| {
                            uploaded_name.set(f.name());
                            uploads.update(|n| *n += 1);
                            uploading.set(true);
                            // The "server" answers with its copy after a moment.
                            set_timeout(
                                move || {
                                    uploaded.try_set(Some(DOT.to_string()));
                                    uploading.try_set(false);
                                },
                                Duration::from_millis(600),
                            );
                        })
                    />
                </div>
            },
        )}
    }
    .into_any()
}

fn markdown() -> AnyView {
    view! {
        {state("basic", view! { <Markdown text=MD_BASIC /> })}
        {state("rich", view! { <Markdown text=MD_RICH /> })}
        {state("other-language", view! { <Markdown text="Mehl **sieben**." lang="de" /> })}
        {state("decision-table", view! { <Markdown text=MD_DECISION /> })}
    }
    .into_any()
}

fn debounce_page() -> AnyView {
    let typed = RwSignal::new(String::new());
    let quiet: Signal<String> = debounced(typed.into(), 400);
    let asked = RwSignal::new(0_usize);
    let answered = RwSignal::new(0_usize);
    let burst = Debounce::new(300);
    view! {
        {state(
            "signal",
            view! {
                <div class="field-group">
                    <label class="field" for="debounce-field">
                        {say(|d| d.search)}
                    </label>
                    <input
                        id="debounce-field"
                        class="input"
                        type="text"
                        prop:value=move || typed.get()
                        on:input=move |ev| typed.set(event_target_value(&ev))
                    />
                </div>
                <p class="muted" data-quiet=move || quiet.get()>
                    {move || quiet.get()}
                </p>
            },
        )}
        {state(
            "tickets",
            view! {
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        data-action="ask"
                        on:click=move |_| {
                            asked.update(|n| *n += 1);
                            burst.run(move |_| answered.update(|n| *n += 1));
                        }
                    >
                        {say(|d| d.ask)}
                    </button>
                </div>
                <p
                    class="muted"
                    data-asked=move || asked.get().to_string()
                    data-answered=move || answered.get().to_string()
                >
                    {move || format!("{} / {}", answered.get(), asked.get())}
                </p>
            },
        )}
    }
    .into_any()
}

// ---- the sheet's pager (0.8.0) -------------------------------------------------------------------

const PAGER_ITEMS: [&str; 6] = ["Leek", "Carrot", "Onion", "Celery", "Parsley", "Garlic"];

/// A sheet that steps through six items. `data-index` is the item shown, `data-steps` counts the
/// steps the app was asked for. The body holds a text field, a range input, a radio group and a
/// block that scrolls sideways: the places where ArrowLeft/Right and a swipe belong to the control.
fn sheet_pager() -> AnyView {
    let open = RwSignal::new(false);
    let index = RwSignal::new(0_usize);
    let steps = RwSignal::new(0_u32);
    let choice = RwSignal::new("a".to_string());
    let last = PAGER_ITEMS.len() - 1;
    let title = Signal::derive(move || PAGER_ITEMS[index.get()].to_string());
    let position = Signal::derive(move || format!("{} of {}", index.get() + 1, PAGER_ITEMS.len()));
    view! {
        {state(
            "sheet-pager",
            view! {
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        data-open="pager"
                        on:click=move |_| open.set(true)
                    >
                        "Open the first item"
                    </button>
                </div>
                <p
                    class="muted"
                    data-index=move || index.get().to_string()
                    data-steps=move || steps.get().to_string()
                >
                    {move || format!("Item {} after {} steps", index.get() + 1, steps.get())}
                </p>
                <Sheet
                    open
                    title
                    position
                    on_prev=Callback::new(move |()| {
                        index.update(|i| *i -= 1);
                        steps.update(|n| *n += 1);
                    })
                    on_next=Callback::new(move |()| {
                        index.update(|i| *i += 1);
                        steps.update(|n| *n += 1);
                    })
                    has_prev=Signal::derive(move || index.get() > 0)
                    has_next=Signal::derive(move || index.get() < last)
                >
                    <p id="pager-text-of-item">{move || format!("About {}.", PAGER_ITEMS[index.get()])}</p>
                    <p>
                        <input id="pager-text" type="text" aria-label="A text field" />
                    </p>
                    <p>
                        <input id="pager-range" type="range" min="0" max="10" aria-label="A range" />
                    </p>
                    <RadioChips
                        label="A radio group"
                        bind=choice
                        options=vec![("a".to_string(), "A".to_string()), ("b".to_string(), "B".to_string())]
                    />
                    <div id="pager-scroll" class="demo-scroll">
                        <div class="demo-wide">"A wide block that scrolls sideways."</div>
                    </div>
                    <p id="pager-plain">"Plain text to press on."</p>
                </Sheet>
            },
        )}
    }
    .into_any()
}

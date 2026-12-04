//! Owner: W3 (flows). The gallery pages of the flows: one page per flow (the app frame as a bare
//! page with its own shell; settings, confirm inline, editor and discard bar, load view, message
//! pages, offline note, shortcuts, image picker, Markdown, debounce), every state in a `state`
//! section. A "live" state works as in an app and writes what happened into the page
//! (`data-*` attributes and a log list), which the browser tests read.
//!
//! The demo's own words are a text table of its own (`demo`), as an app has one.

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
            slug: "settings",
            title: "Settings sections",
            about: "Theme, language, data, delete everything (two confirmations), about.",
            frame: Frame::Gallery,
            view: settings,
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
            </div>
        </Page>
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
    let nav = vec![NavLink::new("/flows/app-frame-own-title", say(|d| d.start))];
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
            </Page>
        </AppFrame>
    }
    .into_any()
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
    view! {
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

fn load_view() -> AnyView {
    let failed_text = say(|d| d.list_failed);
    let ready_text = say(|d| d.three_entries);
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
    }
    .into_any()
}

fn message_page() -> AnyView {
    view! {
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
    view! {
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

//! FileDrop and FileButton: picking files in the browser (0.6.0).
//!
//! | Widget | What it is |
//! |---|---|
//! | [`FileDrop`] | a drop zone that is also a picker. It reads the **bytes** (not text: a bank's export is cp1252) of one to n files, refuses a file over `max_bytes` or of the wrong type with a line that says which, shows a busy state while it reads, and hands the files to `on_files` |
//! | [`FilePicker`] (0.9.0) | a button that picks files and hands the `web_sys::File`s to `on_files` as they are: nothing read, nothing checked, `capture` for the camera |
//! | [`FileButton`] | a button that picks one file and hands its **text** to `on_file`: the control `DataSection`'s import is made of, so an app can offer a second import (an exercise pack beside the savefile) that looks and acts the same |
//!
//! Both are a native `<input type="file">` inside a `<label>`, so the keyboard (Tab, Space or
//! Enter) and the screen reader work as they do for any file field; the label shows the focus
//! (`:has(input:focus-visible)`). A file is read in the page and never leaves it. Markup:
//! docs/markup-contract.md (fixtures `widgets/file-drop*`, `widgets/file-button*`); the classes
//! are in `60-flows.css` (`.file-drop`, `.file-btn`). There is no maud twin: the picking needs a
//! script, and the server-rendered pages have the plain file `Field`.
//!
//! While busy (0.11.0) the input is not `disabled` but `aria-disabled`, so the keyboard focus
//! stays where it was; a press opens no chooser and a drop is ignored (`press.rs`).
//!
//! ```ignore
//! <FileDrop
//!     accept=".csv,text/csv"
//!     multiple=true
//!     max_bytes=5_000_000
//!     on_files=Callback::new(move |files: Vec<PickedFile>| upload(files))
//! />
//! ```

use std::sync::Arc;

use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen_futures::JsFuture;

use super::button::ButtonKind;
use super::common::join_class;
use crate::flows::image::{CameraSide, ReadAs, read_file, size_text};
use crate::flows::settings::ImportedFile;
use crate::icon::{Icon, icon};
use crate::lang::{text_or, texts, use_lang};
use crate::press::{busy_disabled, refuses_press};

/// A file a person picked or dropped, read in full: its name, the type the browser names for it
/// (empty when it does not know one) and its bytes, as they are on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickedFile {
    pub name: String,
    pub mime: String,
    pub bytes: Vec<u8>,
}

/// Why a file is not taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileRefusal {
    /// The file is larger than the limit.
    TooLarge,
    /// The file's type or extension is not in `accept`.
    WrongType,
}

/// Whether a file of this `name` and `mime` type passes an input's `accept` list
/// (`.csv,text/csv,image/*`): an extension matches the end of the name, `group/*` a type group,
/// `type/sub` the type. An empty list takes every file; a file whose browser type is empty
/// passes a type entry (the browser did not say, the app's own parser decides). Dropped files
/// skip the input's own filter, so FileDrop checks them with this.
pub fn accepts(accept: &str, name: &str, mime: &str) -> bool {
    let tokens: Vec<String> = accept
        .split(',')
        .map(|t| t.trim().to_lowercase())
        .filter(|t| !t.is_empty())
        .collect();
    if tokens.is_empty() {
        return true;
    }
    let name = name.to_lowercase();
    let mime = mime.trim().to_lowercase();
    tokens.iter().any(|token| {
        if token.starts_with('.') {
            name.ends_with(token.as_str())
        } else if let Some(group) = token.strip_suffix("/*") {
            mime.is_empty() || mime.starts_with(&format!("{group}/"))
        } else {
            mime.is_empty() || mime == *token
        }
    })
}

/// The check of one file before it is read: `size` in bytes (a float, as the browser gives it).
pub fn check_file(
    accept: &str,
    max_bytes: Option<u64>,
    name: &str,
    mime: &str,
    size: f64,
) -> Option<FileRefusal> {
    if max_bytes.is_some_and(|max| size > max as f64) {
        Some(FileRefusal::TooLarge)
    } else if !accepts(accept, name, mime) {
        Some(FileRefusal::WrongType)
    } else {
        None
    }
}

/// A line under the zone that says why a file was not taken.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Problem {
    TooLarge(String),
    WrongType(String),
    Unreadable(String),
}

/// What FileDrop needs to take a batch of files, cloned into each event handler.
#[derive(Clone)]
struct Intake {
    accept: Arc<str>,
    multiple: bool,
    max_bytes: Option<u64>,
    on_files: Callback<Vec<PickedFile>>,
    busy: Signal<bool>,
    reading: RwSignal<bool>,
    problems: RwSignal<Vec<Problem>>,
}

impl Intake {
    /// Checks `files`, reads the ones that pass and hands them to the app together.
    fn take(&self, files: Vec<web_sys::File>) {
        if self.busy.get_untracked() || self.reading.get_untracked() {
            return;
        }
        let files: Vec<web_sys::File> = if self.multiple {
            files
        } else {
            files.into_iter().take(1).collect()
        };
        let mut problems = Vec::new();
        let mut accepted = Vec::new();
        for file in files {
            match check_file(
                &self.accept,
                self.max_bytes,
                &file.name(),
                &file.type_(),
                file.size(),
            ) {
                Some(FileRefusal::TooLarge) => problems.push(Problem::TooLarge(file.name())),
                Some(FileRefusal::WrongType) => problems.push(Problem::WrongType(file.name())),
                None => accepted.push(file),
            }
        }
        self.problems.set(problems);
        if accepted.is_empty() {
            return;
        }
        self.reading.set(true);
        let (on_files, reading, problems) = (self.on_files, self.reading, self.problems);
        spawn_local(async move {
            let mut picked = Vec::new();
            for file in accepted {
                match read_bytes(&file).await {
                    Some(bytes) => picked.push(PickedFile {
                        name: file.name(),
                        mime: file.type_(),
                        bytes,
                    }),
                    None => {
                        problems.try_update(|list| list.push(Problem::Unreadable(file.name())));
                    }
                }
            }
            reading.try_set(false);
            // The view may have closed while the files were read; its callback is gone then.
            if !picked.is_empty() {
                on_files.try_run(picked);
            }
        });
    }
}

/// The bytes of `file`; `None` when the browser cannot read it.
async fn read_bytes(file: &web_sys::File) -> Option<Vec<u8>> {
    let buffer = JsFuture::from(file.array_buffer()).await.ok()?;
    Some(js_sys::Uint8Array::new(&buffer).to_vec())
}

/// The files of a `FileList`, in order.
fn files_of(list: Option<web_sys::FileList>) -> Vec<web_sys::File> {
    let Some(list) = list else { return Vec::new() };
    (0..list.length()).filter_map(|i| list.get(i)).collect()
}

/// A drop zone that is also a picker: a person drops files on it or activates it (Tab to it,
/// Space or Enter) and chooses them. It reads the bytes of every file that passes `accept` and
/// `max_bytes` and calls `on_files` once with the batch; a file that does not pass gets a line
/// under the zone that names it and says why (too large, wrong type, unreadable), and the rest of
/// the batch still goes through. Without `multiple` only the first file is taken.
///
/// `busy` (the app is sending the files) and its own reading set `aria-busy` and
/// `aria-disabled` (0.11.0: not `disabled`, so the focus stays); a press or a drop in that time
/// is ignored. `label` replaces the built-in text.
#[component]
pub fn FileDrop(
    /// What the zone says; "Drop a file here or choose one" by default.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// The input's `accept` list (`.csv,text/csv`); dropped files are held to it too.
    #[prop(into, default = String::new())]
    accept: String,
    /// More than one file at a time.
    #[prop(optional)]
    multiple: bool,
    /// The size limit of one file in bytes; the zone says it under its label.
    #[prop(optional)]
    max_bytes: Option<u64>,
    /// Gets the files that passed, once per batch.
    on_files: Callback<Vec<PickedFile>>,
    /// The app is busy with the files it got: the zone takes nothing until it is false.
    #[prop(optional, into)]
    busy: Signal<bool>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let lang = use_lang();
    let over = RwSignal::new(false);
    let reading = RwSignal::new(false);
    let problems = RwSignal::new(Vec::<Problem>::new());
    let intake = Intake {
        accept: Arc::from(accept.as_str()),
        multiple,
        max_bytes,
        on_files,
        busy,
        reading,
        problems,
    };
    let working = Signal::derive(move || busy.get() || reading.get());
    let text = move || {
        if reading.get() {
            texts().data.file_reading.to_string()
        } else {
            label.get().unwrap_or_else(|| {
                let t = aba_core::texts(lang.get());
                (if multiple {
                    t.data.drop_files
                } else {
                    t.data.drop_file
                })
                .to_string()
            })
        }
    };
    let root_class = move || {
        let own = if over.get() {
            "file-drop over"
        } else {
            "file-drop"
        };
        join_class(own, class.get())
    };
    let accept_attr = (!accept.is_empty()).then_some(accept);
    let pick = {
        let intake = intake.clone();
        move |ev: leptos::ev::Event| {
            let input = event_target::<web_sys::HtmlInputElement>(&ev);
            let files = files_of(input.files());
            input.set_value("");
            intake.take(files);
        }
    };
    let drop = move |ev: web_sys::DragEvent| {
        ev.prevent_default();
        over.set(false);
        intake.take(files_of(ev.data_transfer().and_then(|dt| dt.files())));
    };
    let hint = move || {
        max_bytes.map(|max| {
            let line = aba_core::fill(
                aba_core::texts(lang.get()).data.file_limit,
                &[("size", &size_text(max))],
            );
            view! { <span class="file-drop-hint">{line}</span> }
        })
    };
    let problem_lines = move || {
        let list = problems.get();
        (!list.is_empty()).then(|| {
            let t = aba_core::texts(lang.get());
            let lines = list
                .into_iter()
                .map(|problem| {
                    let line = match problem {
                        Problem::TooLarge(name) => aba_core::fill(
                            t.data.file_too_large,
                            &[
                                ("name", &name),
                                ("size", &size_text(max_bytes.unwrap_or_default())),
                            ],
                        ),
                        Problem::WrongType(name) => {
                            aba_core::fill(t.data.file_wrong_type, &[("name", &name)])
                        }
                        Problem::Unreadable(name) => {
                            aba_core::fill(t.data.file_unreadable, &[("name", &name)])
                        }
                    };
                    view! { <p class="field-error">{line}</p> }
                })
                .collect_view();
            view! { <div class="file-drop-problems" role="alert">{lines}</div> }
        })
    };
    view! {
        <div class=root_class>
            <label
                class="file-drop-zone"
                on:dragenter=move |ev: web_sys::DragEvent| {
                    ev.prevent_default();
                    over.set(true);
                }
                on:dragover=move |ev: web_sys::DragEvent| {
                    ev.prevent_default();
                    over.set(true);
                }
                on:dragleave=move |_| over.set(false)
                on:drop=drop
            >
                {icon(Icon::ArrowUp)}
                <span class="file-drop-label">{text}</span>
                {hint}
                <input
                    class="sr-only"
                    type="file"
                    accept=accept_attr
                    multiple=multiple
                    aria-disabled=move || busy_disabled(working.get(), false)
                    aria-busy=move || working.get().then_some("true")
                    on:click=move |ev| {
                        refuses_press(&ev, working);
                    }
                    on:change=pick
                />
            </label>
            {problem_lines}
        </div>
    }
}

/// A button that picks one file and hands its name and text to `on_file`: the import control of
/// `DataSection`, for an app's second import (an exercise pack beside the savefile). The text is
/// read as UTF-8; an app that needs bytes uses [`FileDrop`].
///
/// A file the browser cannot read sets `failed` when the app gave one (it shows its own message
/// and points the input at it with `described_by`); without it the button shows the built-in
/// "The file could not be read." under itself.
#[component]
pub fn FileButton(
    /// The button's text; "Choose a file" by default.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// The input's `accept` list (`.json,application/json`).
    #[prop(into, default = String::new())]
    accept: String,
    /// Gets the picked file.
    on_file: Callback<ImportedFile>,
    /// The icon before the text; none by default.
    #[prop(optional)]
    icon: Option<Icon>,
    /// The app handles the last file: the button opens no chooser and says `aria-busy` and
    /// `aria-disabled` until it is false.
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Set to true when a file cannot be read, to false at the next pick.
    #[prop(optional)]
    failed: Option<RwSignal<bool>>,
    /// The id of the element that says what is wrong (`aria-describedby`).
    #[prop(optional, into)]
    described_by: MaybeProp<String>,
) -> impl IntoView {
    let name = text_or(label, |t| t.data.choose_file);
    let own_error = RwSignal::new(false);
    let error = failed.unwrap_or(own_error);
    let accept_attr = (!accept.is_empty()).then_some(accept);
    let pick = move |ev: leptos::ev::Event| {
        let input = event_target::<web_sys::HtmlInputElement>(&ev);
        let file = input.files().and_then(|list| list.get(0));
        input.set_value("");
        let Some(file) = file else { return };
        let name = file.name();
        error.set(false);
        read_file(&file, ReadAs::Text, move |result| match result {
            // The view may have closed while the file was read; its callback is gone then.
            Ok(text) => {
                on_file.try_run(ImportedFile { name, text });
            }
            Err(()) => {
                error.try_set(true);
            }
        });
    };
    let own_message = failed.is_none().then(|| {
        view! {
            {move || {
                error
                    .get()
                    .then(|| {
                        view! {
                            <p class="field-error" role="alert">
                                {move || texts().flows.import_failed}
                            </p>
                        }
                    })
            }}
        }
    });
    view! {
        <label class="btn file-btn">
            {icon.map(crate::icon::icon)}
            <span>{move || name.get()}</span>
            <input
                class="sr-only"
                type="file"
                accept=accept_attr
                aria-disabled=move || busy_disabled(busy.get(), false)
                aria-busy=move || busy.get().then_some("true")
                aria-describedby=move || described_by.get()
                on:click=move |ev| {
                    refuses_press(&ev, busy);
                }
                on:change=pick
            />
        </label>
        {own_message}
    }
}

/// A button that picks files and hands them to the app as they are (0.9.0): the plain "Choose a
/// file" button of a form step, next to a "Record" button, or a picture picker that also offers
/// the camera (`capture`). Unlike [`FileDrop`] it reads nothing and checks nothing: the app gets
/// the `web_sys::File`s and decides (size, type, reading) itself; unlike [`FileButton`] it hands
/// over the file, not its text.
///
/// It is a `label.btn.file-btn` around a hidden `input[type=file]`, so Tab reaches it, Space or
/// Enter opens the chooser and the focus ring is drawn on the label. While `busy` (0.11.0) it opens
/// no chooser and keeps the focus; while `disabled` the input is disabled; the label looks it in
/// both. The input is cleared after every pick, so choosing the same file twice still fires.
///
/// ```ignore
/// <FilePicker label="Choose an audio file" icon=Icon::Mic accept="audio/*"
///     on_files=Callback::new(move |files: Vec<web_sys::File>| load(files)) />
/// <FilePicker label="Take a photo" icon=Icon::Camera accept="image/*" capture=CameraSide::Environment
///     on_files=on_photo />
/// ```
#[component]
pub fn FilePicker(
    /// The button's text; "Choose a file" by default.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// An icon before the text.
    #[prop(optional, into)]
    icon: MaybeProp<Icon>,
    /// The input's `accept` list (`audio/*`, `.json`); written only when not empty.
    #[prop(into, default = String::new())]
    accept: String,
    /// Opens the camera (or the microphone, for `audio/*`) at once on a phone: `capture` with the
    /// side. Written only when set.
    #[prop(optional)]
    capture: Option<CameraSide>,
    /// More than one file at a time.
    #[prop(optional)]
    multiple: bool,
    /// How the button looks (the plain one by default).
    #[prop(optional)]
    kind: ButtonKind,
    /// The input is disabled (and `aria-busy`).
    #[prop(optional, into)]
    disabled: Signal<bool>,
    /// The app is busy with the last file (0.11.0): `aria-busy` and `aria-disabled`, no chooser,
    /// and the focus stays. Use this rather than `disabled` for work in progress.
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Gets the chosen files, in order, once per pick.
    on_files: Callback<Vec<web_sys::File>>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let name = text_or(label, |t| t.data.choose_file);
    let accept_attr = (!accept.is_empty()).then_some(accept);
    let classes = ["btn", kind.class(), "file-btn"]
        .into_iter()
        .filter(|c| !c.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let pick = move |ev: leptos::ev::Event| {
        let input = event_target::<web_sys::HtmlInputElement>(&ev);
        let files = files_of(input.files());
        input.set_value("");
        if !files.is_empty() {
            on_files.run(files);
        }
    };
    view! {
        <label class=super::common::class_attr(classes, class)>
            {move || icon.get().map(|which| crate::icon::icon(which).into_any())}
            <span>{move || name.get()}</span>
            <input
                class="sr-only"
                type="file"
                accept=accept_attr
                capture=capture.map(CameraSide::attribute)
                multiple=multiple
                disabled=move || disabled.get()
                aria-disabled=move || busy_disabled(busy.get(), disabled.get())
                aria-busy=move || (busy.get() || disabled.get()).then_some("true")
                on:click=move |ev| {
                    refuses_press(&ev, busy);
                }
                on:change=pick
            />
        </label>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_list_takes_every_file() {
        assert!(accepts("", "a.bin", "application/octet-stream"));
        assert!(accepts(" , ", "a.bin", ""));
    }

    #[test]
    fn an_extension_matches_the_end_of_the_name_in_any_case() {
        assert!(accepts(".csv", "Export.CSV", ""));
        assert!(accepts(".csv,.txt", "notes.txt", "text/plain"));
        assert!(!accepts(".csv", "export.csv.exe", "text/csv"));
        assert!(!accepts(".csv", "csv", "text/csv"));
    }

    #[test]
    fn a_type_entry_matches_the_type_its_group_or_an_unknown_type() {
        assert!(accepts("application/json", "a.json", "application/json"));
        assert!(!accepts("application/json", "a.png", "image/png"));
        assert!(accepts("image/*", "a.png", "image/png"));
        assert!(!accepts("image/*", "a.json", "application/json"));
        assert!(accepts("image/*", "a.png", ""), "the browser did not say");
        assert!(accepts("text/csv,.csv", "a.bin", "TEXT/CSV"));
    }

    #[test]
    fn a_file_is_checked_for_size_before_type() {
        assert_eq!(
            check_file("", Some(10), "a", "", 11.0),
            Some(FileRefusal::TooLarge)
        );
        assert_eq!(
            check_file("", Some(10), "a", "", 10.0),
            None,
            "the limit itself fits"
        );
        assert_eq!(check_file("", None, "a", "", f64::MAX), None, "no limit");
        assert_eq!(
            check_file(".csv", Some(10), "a.png", "image/png", 1.0),
            Some(FileRefusal::WrongType)
        );
        assert_eq!(
            check_file(".csv", Some(10), "a.png", "image/png", 99.0),
            Some(FileRefusal::TooLarge)
        );
        assert_eq!(
            check_file(".csv", Some(10), "a.csv", "", 0.0),
            None,
            "an empty file"
        );
    }

    #[test]
    fn a_picked_file_keeps_its_bytes() {
        let file = PickedFile {
            name: "bank.csv".into(),
            mime: "text/csv".into(),
            bytes: vec![0xE4, 0xF6, 0xFC],
        };
        assert_eq!(file.clone(), file);
        assert!(
            String::from_utf8(file.bytes).is_err(),
            "cp1252 is not UTF-8"
        );
    }
}

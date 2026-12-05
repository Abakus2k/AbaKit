//! Owner: W3. The settings sections every app has: theme, language, data export and import,
//! delete everything, about and version. Each is a `section.settings-section` named by its
//! heading; an app puts the ones it needs on its settings page, in this order.
//!
//! Delete everything takes two separate confirmations: the first in place (an alert with
//! Continue and Cancel), the second in a sheet that asks to type a word ("DELETE"). When the app
//! supplies a [`SafetyCopy`] the section offers "Download a safety copy first" (ticked): the
//! copy runs before the wipe, and a copy that fails stops it. Cancelling either confirmation
//! (Cancel, Escape, the sheet's x, the back gesture) keeps the data, also while the safety copy
//! is still running: that copy may still finish and be offered, but the wipe does not follow it.
//!
//! Since 0.5.0 a section takes layout classes and `hidden`, the data section takes the import's
//! options as children, and [`try_download_text`] tells a refused download. aba-kit's maud twins
//! `settings_section` and `theme_section` render a section and the theme section without a
//! script.
//!
//! Since 0.5.3 the data section's export and import are optional: an app whose data lives on its
//! own server shows neither.
//!
//! Markup: docs/markup-contract.md, section 3 (Settings sections; fixtures
//! `flows/settings-language`, `settings-about`, `settings-data`, `settings-data-options`,
//! `settings-data-server`, `settings-delete`, `settings-delete-armed`, `settings-theme`,
//! `settings-section`, `settings-section-hidden`).

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;

use super::image::{ReadAs, read_file};
use super::next_tick;
use crate::choice::Segmented;
use crate::form::Bind;
use crate::icon::{Icon, icon};
use crate::lang::{Lang, text as builtin, text_or, use_lang};
use crate::sheet::Sheet;
use crate::theme::ThemePicker;
use crate::util::uid;

/// The classes of a settings section: its own, `danger-zone` for the one that deletes, then the
/// app's (layout only).
fn section_class(danger: bool, more: Option<&str>) -> String {
    let mut class = String::from("settings-section");
    if danger {
        class.push_str(" danger-zone");
    }
    if let Some(more) = more.map(str::trim).filter(|m| !m.is_empty()) {
        class.push(' ');
        class.push_str(more);
    }
    class
}

/// A settings section: a heading and what follows it, as a region named by the heading.
/// `danger` marks the section that deletes (`.danger-zone`). aba-kit's maud twin is
/// `aba_kit::ui::settings_section`.
#[component]
pub fn SettingsSection(
    #[prop(into)] title: Signal<String>,
    #[prop(optional)] danger: bool,
    /// More classes on the section, for layout only.
    #[prop(optional, into)]
    class: MaybeProp<String>,
    /// Hides the section (the `hidden` attribute) while true: a section the app shows only in
    /// some state (one that needs an engine), without a wrapper of its own.
    #[prop(optional, into)]
    hidden: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let id = uid("s");
    let class = move || class.with(|more| section_class(danger, more.as_deref()));
    view! {
        <section class=class aria-labelledby=id.clone() hidden=move || hidden.get()>
            <h2 id=id.clone()>{move || title.get()}</h2>
            {children()}
        </section>
    }
}

/// The theme: the scheme and the palette ([`ThemePicker`]), under "Theme".
#[component]
pub fn ThemeSection(#[prop(optional, into)] title: MaybeProp<String>) -> impl IntoView {
    let title = text_or(title, |t| t.themes.theme);
    view! {
        <SettingsSection title>
            <ThemePicker />
        </SettingsSection>
    }
}

/// The language of the app as a segmented control, each language named in itself. `bind` is
/// the app's language (the signal it gives `AppFrame`); a tap sets it.
#[component]
pub fn LanguageSection(
    #[prop(into)] bind: Bind<Lang>,
    #[prop(optional, into)] title: MaybeProp<String>,
) -> impl IntoView {
    let title = text_or(title, |t| t.flows.language);
    let value = RwSignal::new(bind.value.get_untracked());
    Effect::new(move |_| {
        let now = bind.value.get();
        if value.get_untracked() != now {
            value.set(now);
        }
    });
    let options: Vec<(Lang, Signal<String>)> = Lang::ALL
        .into_iter()
        .map(|l| (l, Signal::stored(l.name().to_string())))
        .collect();
    let on_change = Callback::new(move |l: Lang| bind.set.run(l));
    view! {
        <SettingsSection title>
            <Segmented label=title options value on_change hide_label=true />
        </SettingsSection>
    }
}

/// A file a person picked to import: its name and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedFile {
    pub name: String,
    pub text: String,
}

/// Offers `text` as a file download named `file_name` (a `Blob` and a link with `download`,
/// which the CSP allows). For an export and a safety copy. Nothing on the host. An app that
/// must tell a refused download (a toast) calls [`try_download_text`].
pub fn download_text(file_name: &str, mime: &str, text: &str) {
    let _ = try_download_text(file_name, mime, text);
}

/// [`download_text`] that tells whether the browser got the file: `true` once the download link
/// was clicked, `false` when the browser refused it (no document, the `Blob` or its address
/// failed) and on the host, so the app can say so ("The browser refused the download.").
pub fn try_download_text(file_name: &str, mime: &str, text: &str) -> bool {
    if !crate::util::in_browser() {
        return false;
    }
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return false;
    };
    let parts = js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(text));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type(mime);
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options) else {
        return false;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return false;
    };
    let Ok(a) = document
        .create_element("a")
        .map(|e| e.unchecked_into::<web_sys::HtmlAnchorElement>())
    else {
        let _ = web_sys::Url::revoke_object_url(&url);
        return false;
    };
    a.set_href(&url);
    a.set_download(file_name);
    a.click();
    // The download has its own copy once it started.
    crate::util::after(10_000, move || {
        let _ = web_sys::Url::revoke_object_url(&url);
    });
    true
}

/// Data: export everything as a file and import such a file. Both go through the app:
/// `on_export` makes the file (with [`download_text`]), `on_import` gets the picked file's text.
/// `children` sit between the line and the buttons: the import's options (merge or replace,
/// a `RadioGroup` or a `Segmented` the app reads when the file comes in).
///
/// Both are optional (0.5.3): an app whose data lives on its own server gives neither and the
/// section keeps its heading, its line and the children (what the server keeps, and the app's
/// own warning), with no buttons; one of them alone shows its button only. Such an app gives its
/// [`DeleteEverything`] no `safety_copy`, so the wipe asks twice and takes no copy. It also gives
/// both its own `text`: the section's default line speaks of a file to keep or move, and the
/// wipe's default says "on this device", where the server's copy goes as well.
#[component]
pub fn DataSection(
    /// Makes the export file; without it no export button (0.5.3).
    #[prop(optional)]
    on_export: Option<Callback<()>>,
    /// Gets the picked file; without it no import button and no file input (0.5.3).
    #[prop(optional)]
    on_import: Option<Callback<ImportedFile>>,
    /// The file types the import offers (`accept`): JSON by default.
    #[prop(into, default = "application/json".to_string())]
    accept: String,
    #[prop(optional, into)] title: MaybeProp<String>,
    /// The line under the heading.
    #[prop(optional, into)]
    text: MaybeProp<String>,
    #[prop(optional, into)] export_label: MaybeProp<String>,
    #[prop(optional, into)] import_label: MaybeProp<String>,
    /// Options between the line and the buttons (how an import goes in).
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let title = text_or(title, |t| t.flows.data);
    let line = text_or(text, |t| t.flows.data_text);
    let export = text_or(export_label, |t| t.flows.export);
    let import = text_or(import_label, |t| t.flows.import);
    let failed = builtin(|t| t.flows.import_failed);
    let error = RwSignal::new(false);
    let error_id = uid("import-error");
    let described = {
        let id = error_id.clone();
        move || error.get().then(|| id.clone())
    };
    let export_button = on_export.map(|on_export| {
        view! {
            <button class="btn" type="button" on:click=move |_| on_export.run(())>
                {icon(Icon::ArrowDown)}
                <span>{move || export.get()}</span>
            </button>
        }
    });
    let import_button = on_import.map(|on_import| {
        let pick = move |ev: leptos::ev::Event| {
            let el = event_target::<web_sys::HtmlInputElement>(&ev);
            let file = el.files().and_then(|list| list.get(0));
            el.set_value("");
            let Some(file) = file else { return };
            let name = file.name();
            error.set(false);
            read_file(&file, ReadAs::Text, move |result| match result {
                Ok(text) => on_import.run(ImportedFile { name, text }),
                Err(()) => {
                    error.try_set(true);
                }
            });
        };
        view! {
            <label class="btn file-btn">
                {icon(Icon::ArrowUp)}
                <span>{move || import.get()}</span>
                <input
                    class="sr-only"
                    type="file"
                    accept=accept
                    aria-describedby=described
                    on:change=pick
                />
            </label>
        }
    });
    // No row at all when the app gives neither (its data lives on its own server).
    let buttons = (export_button.is_some() || import_button.is_some()).then(move || {
        view! { <div class="btn-row">{export_button}{import_button}</div> }
    });
    let options = children.map(|c| c());
    view! {
        <SettingsSection title>
            <p>{move || line.get()}</p>
            {options}
            {buttons}
            {move || {
                error
                    .get()
                    .then(|| {
                        view! {
                            <p id=error_id.clone() class="field-error" role="alert">
                                {move || failed.get()}
                            </p>
                        }
                    })
            }}
        </SettingsSection>
    }
}

/// The app's safety copy before everything is deleted: it makes the app's export and offers it
/// as a download ([`download_text`]), and finishes once the copy is made. `Err` (a reason for a
/// person) stops the wipe.
#[derive(Clone)]
pub struct SafetyCopy(Arc<MakeCopy>);

/// What makes a safety copy: a future that finishes once the copy is made.
type MakeCopy = dyn Fn() -> Pin<Box<dyn Future<Output = Result<(), String>>>> + Send + Sync;

impl SafetyCopy {
    /// A copy that waits for something (an export fetched from the server).
    pub fn new<F, Fut>(make: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), String>> + 'static,
    {
        SafetyCopy(Arc::new(move || Box::pin(make())))
    }

    /// A copy made at once (the data is in the page).
    pub fn now(make: impl Fn() -> Result<(), String> + Send + Sync + 'static) -> Self {
        SafetyCopy::new(move || std::future::ready(make()))
    }

    /// Makes the copy.
    pub async fn run(&self) -> Result<(), String> {
        (self.0)().await
    }
}

/// Where the delete-everything flow stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DeleteStep {
    /// Nothing asked: the danger button.
    #[default]
    Idle,
    /// The first confirmation, in place.
    Asked,
    /// The second confirmation: the sheet that asks to type the word.
    Typing,
    /// The safety copy and the wipe run.
    Running,
}

impl DeleteStep {
    /// Whether the sheet of the second confirmation shows.
    pub fn sheet_open(self) -> bool {
        matches!(self, DeleteStep::Typing | DeleteStep::Running)
    }
}

/// Whether `typed` is the word the second confirmation asks for (spaces around and the case do
/// not count).
pub fn word_matches(typed: &str, word: &str) -> bool {
    let typed = typed.trim();
    !typed.is_empty() && typed.to_lowercase() == word.trim().to_lowercase()
}

/// Delete everything: what it deletes, the safety-copy choice (when the app supplies one), the
/// danger button; then the two confirmations (module doc). `on_delete` wipes the data; it runs
/// after both confirmations and after a successful safety copy.
#[component]
pub fn DeleteEverything(
    /// Wipes the data.
    on_delete: Callback<()>,
    /// The app's safety copy; with it the section offers "Download a safety copy first",
    /// ticked.
    #[prop(optional)]
    safety_copy: Option<SafetyCopy>,
    #[prop(optional, into)] title: MaybeProp<String>,
    /// What is deleted: "Deletes every entry on this device. ..." by default.
    #[prop(optional, into)]
    text: MaybeProp<String>,
    /// The word the second confirmation asks to type: "DELETE" ("LÖSCHEN") by default.
    #[prop(optional, into)]
    word: MaybeProp<String>,
    /// The step, for an app or a gallery that shows one; the section keeps its own otherwise.
    #[prop(optional)]
    step: Option<RwSignal<DeleteStep>>,
) -> impl IntoView {
    let step = step.unwrap_or_else(|| RwSignal::new(DeleteStep::Idle));
    let title = text_or(title, |t| t.flows.delete_all);
    let line = text_or(text, |t| t.flows.delete_all_text);
    let word = text_or(word, |t| t.flows.delete_all_word);
    let lang = use_lang();
    let has_copy = safety_copy.is_some();
    let hook = StoredValue::new(safety_copy);
    let ticked = RwSignal::new(true);
    let typed = RwSignal::new(String::new());
    let failure = RwSignal::new(None::<String>);
    let sheet_open = RwSignal::new(step.get_untracked().sheet_open());
    // The number of the current run: a cancel during the safety copy counts it up, so the
    // copy's task (which still finishes) sees it is not the current run and never wipes.
    let run = StoredValue::new(0_u64);
    let start_btn = NodeRef::<leptos::html::Button>::new();
    let stay_btn = NodeRef::<leptos::html::Button>::new();
    let word_input = NodeRef::<leptos::html::Input>::new();
    let check_id = uid("c");
    let word_id = uid("word");

    let focus_start = move || {
        next_tick(move || {
            if let Some(el) = start_btn.try_get_untracked().flatten() {
                let _ = el.focus();
            }
        })
    };
    // The sheet follows the step.
    Effect::new(move |_| {
        let open = step.get().sheet_open();
        if sheet_open.get_untracked() != open {
            sheet_open.set(open);
        }
    });
    // The sheet closed itself (Escape, its x, the backdrop, the back gesture) or its Cancel was
    // pressed: cancelled, also while the safety copy runs.
    Effect::new(move |_| {
        if sheet_open.get() {
            return;
        }
        match step.get_untracked() {
            DeleteStep::Typing => {}
            DeleteStep::Running => run.update_value(|n| *n += 1),
            DeleteStep::Idle | DeleteStep::Asked => return,
        }
        step.set(DeleteStep::Idle);
        typed.set(String::new());
        focus_start();
    });

    let ask = move |_| {
        step.set(DeleteStep::Asked);
        next_tick(move || {
            if let Some(el) = stay_btn.try_get_untracked().flatten() {
                let _ = el.focus();
            }
        });
    };
    let stay = move |_| {
        step.set(DeleteStep::Idle);
        focus_start();
    };
    let go_on = move |_| {
        typed.set(String::new());
        failure.set(None);
        step.set(DeleteStep::Typing);
        // After the sheet's showModal, which focuses its first control (the x).
        crate::util::after(30, move || {
            if let Some(el) = word_input.try_get_untracked().flatten() {
                let _ = el.focus();
            }
        });
    };
    let matched = move || word_matches(&typed.get(), &word.get());
    let wipe = move || {
        if !matched() || step.get_untracked() == DeleteStep::Running {
            return;
        }
        run.update_value(|n| *n += 1);
        let this_run = run.get_value();
        step.set(DeleteStep::Running);
        failure.set(None);
        let copy = if ticked.get_untracked() {
            hook.get_value()
        } else {
            None
        };
        spawn_local(async move {
            let result = match copy {
                Some(copy) => copy.run().await,
                None => Ok(()),
            };
            // Cancelled while the copy ran, the app moved the step, or the section is gone:
            // keep the data.
            if run.try_get_value() != Some(this_run)
                || step.try_get_untracked() != Some(DeleteStep::Running)
            {
                return;
            }
            if let Err(reason) = result {
                failure.try_set(Some(reason));
                step.try_set(DeleteStep::Typing);
                return;
            }
            on_delete.run(());
            typed.try_set(String::new());
            step.try_set(DeleteStep::Idle);
            focus_start();
        });
    };

    let copy_line = has_copy.then(|| {
        let label = builtin(|t| t.flows.safety_copy);
        view! {
            <label class="check-line">
                <input
                    id=check_id
                    type="checkbox"
                    checked=move || ticked.get()
                    prop:checked=move || ticked.get()
                    disabled=move || step.get() == DeleteStep::Running
                    on:change=move |ev| ticked.set(event_target_checked(&ev))
                />
                <span>{move || label.get()}</span>
            </label>
        }
    });
    let really = builtin(|t| t.flows.really_delete_all);
    let go_on_label = builtin(|t| t.flows.continue_);
    let cancel = builtin(|t| t.existing.cancel);
    let action = move || match step.get() {
        DeleteStep::Idle => view! {
            <div class="btn-row">
                <button node_ref=start_btn class="btn danger" type="button" on:click=ask>
                    {icon(Icon::Trash)}
                    <span>{move || title.get()}</span>
                </button>
            </div>
        }
        .into_any(),
        _ => view! {
            <div class="notice error" role="alert">
                {icon(Icon::Warning)}
                <div class="notice-body">
                    <p>{move || really.get()}</p>
                </div>
                <div class="notice-actions">
                    <button
                        class="btn danger"
                        type="button"
                        disabled=move || step.get() != DeleteStep::Asked
                        on:click=go_on
                    >
                        <span>{move || go_on_label.get()}</span>
                    </button>
                    <button
                        node_ref=stay_btn
                        class="btn"
                        type="button"
                        disabled=move || step.get() == DeleteStep::Running
                        on:click=stay
                    >
                        <span>{move || cancel.get()}</span>
                    </button>
                </div>
            </div>
        }
        .into_any(),
    };
    let final_title = builtin(|t| t.flows.delete_all_final);
    let close_label = builtin(|t| t.existing.close);
    let explain = Signal::derive(move || {
        aba_core::fill(
            aba_core::texts(lang.get()).flows.delete_all_type,
            &[("word", &word.get())],
        )
    });
    let type_label = Signal::derive(move || {
        aba_core::fill(
            aba_core::texts(lang.get()).flows.delete_all_type_label,
            &[("word", &word.get())],
        )
    });
    let word_id_for = word_id.clone();
    view! {
        <SettingsSection title danger=true>
            <p>{move || line.get()}</p>
            {copy_line}
            {action}
            <Sheet open=sheet_open title=final_title back_closes=true close_label>
                <form
                    novalidate
                    on:submit=move |ev| {
                        ev.prevent_default();
                        wipe();
                    }
                >
                    <p>{move || explain.get()}</p>
                    <div class="field-group">
                        <label class="field" for=word_id_for.clone()>
                            {move || type_label.get()}
                        </label>
                        <input
                            node_ref=word_input
                            id=word_id.clone()
                            class="input"
                            type="text"
                            autocomplete="off"
                            autocapitalize="off"
                            spellcheck="false"
                            prop:value=move || typed.get()
                            on:input=move |ev| typed.set(event_target_value(&ev))
                        />
                    </div>
                    {move || {
                        failure
                            .get()
                            .map(|reason| {
                                let t = aba_core::texts(lang.get());
                                view! {
                                    <p class="field-error" role="alert">
                                        {aba_core::fill(t.flows.safety_copy_failed, &[("reason", &reason)])}
                                    </p>
                                }
                            })
                    }}
                    <div class="btn-row">
                        <button class="btn" type="button" on:click=move |_| sheet_open.set(false)>
                            <span>{move || cancel.get()}</span>
                        </button>
                        <button
                            class="btn danger"
                            type="submit"
                            disabled=move || !matched() || step.get() == DeleteStep::Running
                            aria-busy=move || (step.get() == DeleteStep::Running).then_some("true")
                        >
                            {icon(Icon::Trash)}
                            <span>{move || title.get()}</span>
                        </button>
                    </div>
                </form>
            </Sheet>
        </SettingsSection>
    }
}

/// About the app: its version and build (a commit) as a key-value list; `children` add lines
/// (a licence, a link to the source).
#[component]
pub fn AboutSection(
    #[prop(into)] version: Signal<String>,
    /// The build: a commit, a date.
    #[prop(optional, into)]
    build_id: MaybeProp<String>,
    #[prop(optional, into)] title: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let title = text_or(title, |t| t.flows.about);
    let version_label = builtin(|t| t.flows.version);
    let build_label = builtin(|t| t.flows.build);
    view! {
        <SettingsSection title>
            <dl class="kv">
                <div>
                    <dt>{move || version_label.get()}</dt>
                    <dd>{move || version.get()}</dd>
                </div>
                {move || {
                    build_id
                        .get()
                        .map(|b| {
                            view! {
                                <div>
                                    <dt>{move || build_label.get()}</dt>
                                    <dd>{b}</dd>
                                </div>
                            }
                        })
                }}
            </dl>
            {children.map(|c| c())}
        </SettingsSection>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_section_keeps_its_own_classes_first() {
        assert_eq!(section_class(false, None), "settings-section");
        assert_eq!(
            section_class(true, Some(" wide ")),
            "settings-section danger-zone wide"
        );
        assert_eq!(section_class(false, Some("  ")), "settings-section");
    }

    #[test]
    fn the_host_offers_no_download() {
        assert!(!try_download_text("a.json", "application/json", "{}"));
    }

    #[test]
    fn the_word_is_typed_in_any_case() {
        assert!(word_matches("DELETE", "DELETE"));
        assert!(word_matches(" delete ", "DELETE"));
        assert!(word_matches("löschen", "LÖSCHEN"));
        assert!(!word_matches("", "DELETE"));
        assert!(!word_matches("DELET", "DELETE"));
        assert!(!word_matches("DELETE IT", "DELETE"));
    }

    #[test]
    fn the_sheet_shows_for_the_second_confirmation_only() {
        assert!(!DeleteStep::Idle.sheet_open());
        assert!(!DeleteStep::Asked.sheet_open());
        assert!(DeleteStep::Typing.sheet_open());
        assert!(DeleteStep::Running.sheet_open());
    }

    #[test]
    fn a_safety_copy_runs_now_or_later() {
        let ok = SafetyCopy::now(|| Ok(()));
        let no = SafetyCopy::now(|| Err("the disk is full".to_string()));
        let later = SafetyCopy::new(|| async { Ok(()) });
        // The futures finish without waiting: poll them once by hand.
        let waker = std::task::Waker::noop();
        let mut cx = std::task::Context::from_waker(waker);
        for (copy, want) in [
            (ok, Ok(())),
            (no, Err("the disk is full".to_string())),
            (later, Ok(())),
        ] {
            let mut fut = Box::pin(async move { copy.run().await });
            assert_eq!(fut.as_mut().poll(&mut cx), std::task::Poll::Ready(want));
        }
    }
}

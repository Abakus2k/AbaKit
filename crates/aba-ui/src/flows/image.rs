//! Owner: W3. An image picker with a preview: choose a picture (the gallery, the camera, the
//! files on a PC), see it at once, choose another or remove it.
//!
//! The preview is a `data:` URL read with a `FileReader`, never a `blob:` URL: the apps' CSP
//! allows images only from the own origin and `data:`.
//!
//! Markup: docs/markup-contract.md, section 3 (ImagePicker; fixtures `flows/image-picker`,
//! `flows/image-picker-chosen`).

use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;

use crate::form::Bind;
use crate::icon::{Icon, icon};
use crate::lang::{text_or, use_lang};
use crate::util::uid;

/// How a picked file is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReadAs {
    /// A `data:` URL (a picture's preview).
    DataUrl,
    /// Its text (an import file).
    Text,
}

/// Reads `file` in the browser and hands the result to `done` (`Err` when the browser cannot
/// read it).
pub(crate) fn read_file(
    file: &web_sys::File,
    how: ReadAs,
    done: impl FnOnce(Result<String, ()>) + 'static,
) {
    let Ok(reader) = web_sys::FileReader::new() else {
        done(Err(()));
        return;
    };
    let done = Rc::new(RefCell::new(Some(done)));
    let finish = {
        let done = done.clone();
        move |result: Result<String, ()>| {
            if let Some(f) = done.borrow_mut().take() {
                f(result);
            }
        }
    };
    let on_load = {
        let reader = reader.clone();
        let finish = finish.clone();
        Closure::once_into_js(move |_: web_sys::ProgressEvent| {
            let text = reader.result().ok().and_then(|v| v.as_string());
            finish(text.ok_or(()));
        })
    };
    let on_error = {
        let finish = finish.clone();
        Closure::once_into_js(move |_: web_sys::ProgressEvent| finish(Err(())))
    };
    reader.set_onload(Some(on_load.unchecked_ref()));
    reader.set_onerror(Some(on_error.unchecked_ref()));
    let started = match how {
        ReadAs::DataUrl => reader.read_as_data_url(file),
        ReadAs::Text => reader.read_as_text(file),
    };
    if started.is_err() {
        finish(Err(()));
    }
}

/// A byte count for a person: `512 KB`, `10 MB` (1024-based, no decimals).
pub fn size_text(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * 1024;
    if bytes >= MB {
        format!("{} MB", bytes.div_ceil(MB))
    } else if bytes >= KB {
        format!("{} KB", bytes.div_ceil(KB))
    } else {
        format!("{bytes} B")
    }
}

/// Why a picked file is refused before it is read: too large, or not a picture. A file whose
/// type the picker does not name passes (the app's server decides).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    TooLarge,
    NotAPicture,
}

/// The check of a picked file (`size` in bytes, `mime` as the browser names it).
pub fn check_picture(size: f64, mime: &str, max_bytes: u64) -> Option<Refusal> {
    if size > max_bytes as f64 {
        Some(Refusal::TooLarge)
    } else if !mime.is_empty() && !mime.starts_with("image/") {
        Some(Refusal::NotAPicture)
    } else {
        None
    }
}

/// A picture with its preview: "Choose a picture" (a file input in a label that looks like a
/// button); once there is one, its preview, "Choose another" and "Remove". The value is the
/// picture as a `data:` URL (or the same-origin address of a stored one); `on_file` gets the
/// file itself for an app that uploads it. A file over `max_bytes` or one that is not a picture
/// is refused with an error line.
#[component]
pub fn ImagePicker(
    /// The picture: a `data:` URL after a pick, or the address of a stored picture; `None`
    /// for none.
    #[prop(into)]
    bind: Bind<Option<String>>,
    /// The largest file in bytes (10 MB by default).
    #[prop(default = 10 * 1024 * 1024)]
    max_bytes: u64,
    /// Runs with the picked file once its preview is read.
    #[prop(optional)]
    on_file: Option<Callback<web_sys::File>>,
    /// The preview's alternative text: "Preview" by default.
    #[prop(optional, into)]
    alt: MaybeProp<String>,
    #[prop(optional, into)] choose_label: MaybeProp<String>,
    #[prop(optional, into)] choose_another_label: MaybeProp<String>,
    #[prop(optional, into)] remove_label: MaybeProp<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    let alt = text_or(alt, |t| t.flows.preview);
    let choose = text_or(choose_label, |t| t.flows.choose_picture);
    let another = text_or(choose_another_label, |t| t.flows.choose_another);
    let remove = text_or(remove_label, |t| t.flows.remove);
    let lang = use_lang();
    let error = RwSignal::new(None::<Refusal>);
    let error_id = uid("img-error");
    let input = NodeRef::<leptos::html::Input>::new();
    let has = move || bind.value.with(Option::is_some);
    let pick = move |ev: leptos::ev::Event| {
        let el = event_target::<web_sys::HtmlInputElement>(&ev);
        let file = el.files().and_then(|list| list.get(0));
        // Picking the same file again must fire `change` again.
        el.set_value("");
        let Some(file) = file else { return };
        if let Some(refusal) = check_picture(file.size(), &file.type_(), max_bytes) {
            error.set(Some(refusal));
            return;
        }
        error.set(None);
        let keep = file.clone();
        read_file(&file, ReadAs::DataUrl, move |result| match result {
            Ok(url) => {
                bind.set.run(Some(url));
                if let Some(f) = on_file {
                    f.run(keep);
                }
            }
            Err(()) => {
                error.try_set(Some(Refusal::NotAPicture));
            }
        });
    };
    let remove_now = move |_| {
        bind.set.run(None);
        error.set(None);
        // The button goes away with the picture: the focus moves to the file input.
        super::next_tick(move || {
            if let Some(el) = input.try_get_untracked().flatten() {
                let _ = el.focus();
            }
        });
    };
    let error_text = move || {
        error.get().map(|refusal| {
            let t = aba_core::texts(lang.get());
            match refusal {
                Refusal::TooLarge => aba_core::fill(
                    t.flows.picture_too_large,
                    &[("size", &size_text(max_bytes))],
                ),
                Refusal::NotAPicture => t.flows.not_a_picture.to_string(),
            }
        })
    };
    let described = {
        let id = error_id.clone();
        move || error.get().map(|_| id.clone())
    };
    view! {
        <div class="image-picker">
            {move || match bind.value.get() {
                Some(src) => {
                    view! { <img class="image-picker-preview" src=src alt=move || alt.get() /> }
                        .into_any()
                }
                None => view! { <div class="image-picker-preview empty">{icon(Icon::Image)}</div> }.into_any(),
            }}
            <div class="btn-row">
                <label class="btn file-btn">
                    {icon(Icon::Image)}
                    <span>{move || if has() { another.get() } else { choose.get() }}</span>
                    <input
                        node_ref=input
                        class="sr-only"
                        type="file"
                        accept="image/*"
                        disabled=move || disabled.get()
                        aria-describedby=described
                        on:change=pick
                    />
                </label>
                {move || {
                    has()
                        .then(|| {
                            view! {
                                <button
                                    class="btn ghost"
                                    type="button"
                                    disabled=move || disabled.get()
                                    on:click=remove_now
                                >
                                    {icon(Icon::Trash)}
                                    <span>{move || remove.get()}</span>
                                </button>
                            }
                        })
                }}
            </div>
            {move || {
                error_text()
                    .map(|text| {
                        view! {
                            <p id=error_id.clone() class="field-error" role="alert">
                                {text}
                            </p>
                        }
                    })
            }}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_as_a_person_says_them() {
        assert_eq!(size_text(10 * 1024 * 1024), "10 MB");
        assert_eq!(size_text(512 * 1024), "512 KB");
        assert_eq!(size_text(1500), "2 KB");
        assert_eq!(size_text(900), "900 B");
    }

    #[test]
    fn a_file_is_checked_before_it_is_read() {
        assert_eq!(check_picture(100.0, "image/png", 1000), None);
        assert_eq!(check_picture(100.0, "", 1000), None, "no type named");
        assert_eq!(
            check_picture(1001.0, "image/png", 1000),
            Some(Refusal::TooLarge)
        );
        assert_eq!(
            check_picture(10.0, "application/pdf", 1000),
            Some(Refusal::NotAPicture)
        );
    }
}

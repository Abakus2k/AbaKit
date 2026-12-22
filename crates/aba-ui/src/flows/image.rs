//! An image picker with a preview: choose a picture (the gallery,
//! the camera, the files on a PC), see it at once, choose another or remove it. Since 0.5.0 it
//! can offer a "Take a photo" button that opens the camera at once (`capture`), shows that the
//! app is busy with the picture (`busy`, an upload), and leaves the preview to the app
//! (`preview=false`: no `FileReader`; the app uploads the file and shows the server's copy).
//!
//! The preview is a `data:` URL read with a `FileReader`, never a `blob:` URL: the apps' CSP
//! allows images only from the own origin and `data:`.
//!
//! Markup: docs/markup-contract.md, section 3 (ImagePicker; fixtures `flows/image-picker`,
//! `flows/image-picker-chosen`, `flows/image-picker-capture`, `flows/image-picker-busy`).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;

use crate::form::Bind;
use crate::icon::{Icon, icon};
use crate::lang::{text_or, use_lang};
use crate::util::{in_browser, uid};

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

/// Which camera a "Take a photo" button opens (the input's `capture`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraSide {
    /// The front camera, facing the person (`capture="user"`): a face for an avatar.
    User,
    /// The back camera (`capture="environment"`): a thing, a page, a meal.
    Environment,
}

impl CameraSide {
    /// The value of the input's `capture` attribute.
    pub const fn attribute(self) -> &'static str {
        match self {
            CameraSide::User => "user",
            CameraSide::Environment => "environment",
        }
    }
}

/// How the preview shows a picture whose shape is not the preview's (0.11.0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PreviewFit {
    /// Fills the preview and is cut at its edges: a square face.
    #[default]
    Cover,
    /// Shows the whole picture: an upright portrait keeps its head.
    Contain,
}

/// The classes of the preview, or of the frame that stands in for it.
fn preview_class(empty: bool, fit: PreviewFit, shaped: bool) -> String {
    let mut class = String::from("image-picker-preview");
    if empty {
        class.push_str(" empty");
    } else if fit == PreviewFit::Contain {
        class.push_str(" contain");
    }
    if shaped {
        class.push_str(" shaped");
    }
    class
}

/// What a picked file that passed the checks goes to: the `FileReader` for the preview, or
/// straight to the app (no preview of the picker's own).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Picked {
    ReadPreview,
    HandOver,
}

fn picked(preview: bool) -> Picked {
    if preview {
        Picked::ReadPreview
    } else {
        Picked::HandOver
    }
}

/// A picture with its preview: "Choose a picture" (a file input in a label that looks like a
/// button) and, with `capture`, "Take a photo" (the same with the camera); once there is one,
/// its preview, "Choose another" and "Remove". The value is the picture as a `data:` URL (or the
/// same-origin address of a stored one); `on_file` gets the file itself for an app that uploads
/// it. A file over `max_bytes` or one that is not a picture is refused with an error line. A
/// later pick and "Remove" win over an earlier read that is not done yet (0.11.0).
///
/// ```ignore
/// // An avatar that the app uploads: no preview of the picker's own, busy while it uploads,
/// // the server's copy as the value afterwards.
/// <ImagePicker bind=avatar_url on_file=upload preview=false busy=uploading
///     capture=CameraSide::User />
/// // An upright portrait, shown whole in a preview of its shape.
/// <ImagePicker bind=portrait fit=PreviewFit::Contain aspect="2 / 3" />
/// ```
#[component]
pub fn ImagePicker(
    /// The picture: a `data:` URL after a pick, or the address of a stored picture; `None`
    /// for none.
    #[prop(into)]
    bind: Bind<Option<String>>,
    /// The largest file in bytes (10 MB by default).
    #[prop(default = 10 * 1024 * 1024)]
    max_bytes: u64,
    /// Runs with the picked file once its preview is read (at once with `preview=false`).
    #[prop(optional)]
    on_file: Option<Callback<web_sys::File>>,
    /// The preview's alternative text: "Preview" by default.
    #[prop(optional, into)]
    alt: MaybeProp<String>,
    #[prop(optional, into)] choose_label: MaybeProp<String>,
    #[prop(optional, into)] choose_another_label: MaybeProp<String>,
    #[prop(optional, into)] remove_label: MaybeProp<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// A second button, "Take a photo", that opens this camera at once (on a phone; a PC offers
    /// its files).
    #[prop(optional)]
    capture: Option<CameraSide>,
    /// The "Take a photo" button's text: "Take a photo" by default.
    #[prop(optional, into)]
    capture_label: MaybeProp<String>,
    /// The app works on the picture (an upload): the buttons are disabled and say so
    /// (`aria-busy`), a small spinner in place of the first one's icon.
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Reads a picked file into a `data:` URL for the preview (true, the default). False: the
    /// picker leaves `bind` to the app and hands the file to `on_file` at once (an app that
    /// uploads it and shows the server's copy, without reading a large photo twice).
    #[prop(default = true)]
    preview: bool,
    /// How the preview shows the picture: cut to fill it (the default) or whole.
    #[prop(optional)]
    fit: PreviewFit,
    /// The preview's shape as CSS writes a ratio (`"2 / 3"`); a square without one. Its width
    /// stays.
    #[prop(optional, into)]
    aspect: MaybeProp<String>,
) -> impl IntoView {
    let alt = text_or(alt, |t| t.flows.preview);
    let choose = text_or(choose_label, |t| t.flows.choose_picture);
    let another = text_or(choose_another_label, |t| t.flows.choose_another);
    let remove = text_or(remove_label, |t| t.flows.remove);
    let take = text_or(capture_label, |t| t.flows.take_photo);
    let lang = use_lang();
    let error = RwSignal::new(None::<Refusal>);
    let error_id = uid("img-error");
    let input = NodeRef::<leptos::html::Input>::new();
    let has = move || bind.value.with(Option::is_some);
    // Counts the picks and removals: a read that was overtaken is dropped. Shared with the
    // reader's callback, which can run after the picker is gone.
    let latest = StoredValue::new(Arc::new(AtomicU64::new(0)));
    let overtake = move || latest.with_value(|n| n.fetch_add(1, Ordering::Relaxed) + 1);
    let shaped = move || aspect.with(Option::is_some);
    let shape = move || aspect.get().filter(|_| in_browser());
    let off = move || disabled.get() || busy.get();
    let busy_attr = move || busy.get().then_some("true");
    let pick = move |ev: leptos::ev::Event| {
        let el = event_target::<web_sys::HtmlInputElement>(&ev);
        let file = el.files().and_then(|list| list.get(0));
        // Picking the same file again must fire `change` again.
        el.set_value("");
        let Some(file) = file else { return };
        let mine = overtake();
        if let Some(refusal) = check_picture(file.size(), &file.type_(), max_bytes) {
            error.set(Some(refusal));
            return;
        }
        error.set(None);
        if picked(preview) == Picked::HandOver {
            if let Some(f) = on_file {
                f.run(file);
            }
            return;
        }
        let keep = file.clone();
        let count = latest.with_value(Arc::clone);
        read_file(&file, ReadAs::DataUrl, move |result| {
            if count.load(Ordering::Relaxed) != mine {
                return;
            }
            // The view may be closed by now: `try_run`, which a callback that went with it
            // answers with nothing.
            match result {
                Ok(url) => {
                    bind.set.try_run(Some(url));
                    if let Some(f) = on_file {
                        f.try_run(keep);
                    }
                }
                Err(()) => {
                    error.try_set(Some(Refusal::NotAPicture));
                }
            }
        });
    };
    let remove_now = move |_| {
        overtake();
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
    let camera = capture.map(|side| {
        let described = described.clone();
        view! {
            <label class="btn file-btn">
                {icon(Icon::Camera)}
                <span>{move || take.get()}</span>
                <input
                    class="sr-only"
                    type="file"
                    accept="image/*"
                    capture=side.attribute()
                    disabled=off
                    aria-busy=busy_attr
                    aria-describedby=described
                    on:change=pick
                />
            </label>
        }
    });
    // While busy a small spinner stands in for the first button's icon (as a busy Button).
    let first_icon = move || {
        if busy.get() {
            view! { <span class="spinner small" aria-hidden="true"></span> }.into_any()
        } else {
            icon(Icon::Image).into_any()
        }
    };
    view! {
        <div class="image-picker">
            {move || match bind.value.get() {
                Some(src) => {
                    view! {
                        <img
                            class=move || preview_class(false, fit, shaped())
                            style:aspect-ratio=shape
                            src=src
                            alt=move || alt.get()
                        />
                    }
                        .into_any()
                }
                None => {
                    view! {
                        <div class=move || preview_class(true, fit, shaped()) style:aspect-ratio=shape>
                            {icon(Icon::Image)}
                        </div>
                    }
                        .into_any()
                }
            }}
            <div class="btn-row">
                <label class="btn file-btn">
                    {first_icon}
                    <span>{move || if has() { another.get() } else { choose.get() }}</span>
                    <input
                        node_ref=input
                        class="sr-only"
                        type="file"
                        accept="image/*"
                        disabled=off
                        aria-busy=busy_attr
                        aria-describedby=described
                        on:change=pick
                    />
                </label>
                {camera}
                {move || {
                    has()
                        .then(|| {
                            view! {
                                <button
                                    class="btn ghost"
                                    type="button"
                                    disabled=off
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
    fn the_camera_side_is_the_capture_value() {
        assert_eq!(CameraSide::User.attribute(), "user");
        assert_eq!(CameraSide::Environment.attribute(), "environment");
    }

    #[test]
    fn without_a_preview_the_file_goes_straight_to_the_app() {
        assert_eq!(picked(true), Picked::ReadPreview);
        assert_eq!(picked(false), Picked::HandOver);
    }

    #[test]
    fn the_preview_says_its_fit_and_shape_in_classes() {
        let plain = preview_class(false, PreviewFit::Cover, false);
        assert_eq!(plain, "image-picker-preview");
        let whole = preview_class(false, PreviewFit::Contain, true);
        assert_eq!(whole, "image-picker-preview contain shaped");
        let empty = preview_class(true, PreviewFit::Contain, false);
        assert_eq!(empty, "image-picker-preview empty");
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

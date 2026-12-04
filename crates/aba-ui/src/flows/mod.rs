//! Owner: W3 in 0.4.0; frozen in the 0.5.0 wave (docs/conventions.md, section 13: `markdown.rs`
//! belongs to the blocks worker, every other file to the flows worker). The flows: workflows that
//! repeat in the apps, built once (his "workflows as widgets"). Each file holds one flow and names
//! its section of docs/markup-contract.md.
//!
//! | File | Flow |
//! |---|---|
//! | `frame.rs` | [`AppFrame`](frame::AppFrame): language, theme (the person's choice over the app's default look), toasts, the shell (title, `<html lang>`, focus after a navigation), keyboard listeners |
//! | `settings.rs` | the settings sections: theme, language, data export and import, delete everything, about |
//! | `confirm.rs` | [`ConfirmInline`](confirm::ConfirmInline): a button that asks "Sure?" in place |
//! | `editor.rs` | [`EditorFrame`](editor::EditorFrame) and [`DiscardBar`](editor::DiscardBar): the unsaved-changes guard |
//! | `load.rs` | [`LoadView`](load::LoadView): loading, error with retry, not found, the content |
//! | `message.rs` | [`MessagePage`](message::MessagePage): not found, fault, no access |
//! | `offline.rs` | [`OfflineNote`](offline::OfflineNote) with a retry when the connection is back |
//! | `keys.rs` | [`KeyboardShortcuts`](keys::KeyboardShortcuts) and [`KeyHint`](keys::KeyHint) |
//! | `image.rs` | [`ImagePicker`](image::ImagePicker) with a preview |
//! | `markdown.rs` | [`Markdown`](markdown::Markdown): pulldown-cmark, raw HTML shown as text |
//! | `debounce.rs` | [`debounced`](debounce::debounced) and [`Debounce`](debounce::Debounce) |
//!
//! A flow writes the buttons and notices of the contract itself (the same classes as the
//! widgets of `crate::widgets`), so it depends on no widget built in the same wave. Their
//! crate-root names are in `src/api/flows.rs` (the same owner).

pub mod confirm;
pub mod debounce;
pub mod editor;
pub mod frame;
pub mod image;
pub mod keys;
pub mod load;
pub mod markdown;
pub mod message;
pub mod offline;
pub mod settings;

/// Focuses `el` in a browser (nothing on the host or when it is gone).
pub(crate) fn focus_el(el: Option<web_sys::HtmlElement>) {
    if let Some(el) = el {
        let _ = el.focus();
    }
}

/// Runs `f` on the next turn of the browser's event loop (after Leptos has put a change into
/// the document); nothing on the host.
pub(crate) fn next_tick(f: impl FnOnce() + 'static) {
    crate::util::after(0, f);
}

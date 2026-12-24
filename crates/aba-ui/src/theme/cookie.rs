//! The person's theme in this browser: the `aba_theme` cookie every app shares, this app's own
//! cookie over it (`aba_core::theme` holds the names, the value and the domain rules,
//! docs/themes.md) and the move from the 0.3 `localStorage` key. Off a browser (the markup tests)
//! nothing is read or written.

use aba_core::theme::{self as core_theme, Look, StoredTheme, ThemeChoice};
use wasm_bindgen::JsCast;

use crate::util::in_browser;

fn html_document() -> Option<web_sys::HtmlDocument> {
    if !in_browser() {
        return None;
    }
    web_sys::window()?
        .document()?
        .dyn_into::<web_sys::HtmlDocument>()
        .ok()
}

fn local_storage() -> Option<web_sys::Storage> {
    if !in_browser() {
        return None;
    }
    web_sys::window()?.local_storage().ok()?
}

/// The page's host with its port, and whether it came over https.
fn page_address() -> (String, bool) {
    let location = web_sys::window().map(|w| w.location());
    let host = location
        .as_ref()
        .and_then(|l| l.host().ok())
        .unwrap_or_default();
    let secure = location
        .and_then(|l| l.protocol().ok())
        .is_some_and(|p| p == "https:");
    (host, secure)
}

/// What this browser keeps for this app: the shared choice and the app's own theme. Nothing off a
/// browser.
pub(crate) fn read_stored_theme() -> StoredTheme {
    html_document()
        .and_then(|document| document.cookie().ok())
        .map(|cookies| StoredTheme::from_cookies(&cookies, &page_address().0))
        .unwrap_or_default()
}

/// The person's choice that counts in this app: its own theme when it has one ("Override the Aba
/// theme"), else the `aba_theme` cookie every app shares; `None` when there is no cookie (and off a
/// browser).
pub fn read_theme_cookie() -> Option<ThemeChoice> {
    read_stored_theme().choice()
}

/// Stores `choice` for a year where a pick in this app goes. Without a theme of its own that is the
/// `aba_theme` cookie: for every app under abaserver.net on such a host, for this host otherwise.
/// An app with its own theme changes that one only, and a part `choice` leaves open stays as it is.
/// `Secure` over https. Whether the browser kept it (`false` when cookies are refused, and off a
/// browser).
pub fn write_theme_cookie(choice: ThemeChoice) -> bool {
    match read_stored_theme().own {
        Some(own) => write_own_theme(Some(own.merged(choice).look(super::state::document_look()))),
        None => write_shared_theme(choice),
    }
}

/// Stores `choice` in the cookie every app shares. Whether the browser kept it.
pub(crate) fn write_shared_theme(choice: ThemeChoice) -> bool {
    let Some(document) = html_document() else {
        return false;
    };
    let (host, secure) = page_address();
    for line in core_theme::set_cookie_headers(choice, &host, secure) {
        let _ = document.set_cookie(&line);
    }
    read_stored_theme().shared == Some(choice)
}

/// Gives this app the theme `own`, or takes it away (`None`). Whether the browser did it.
pub(crate) fn write_own_theme(own: Option<Look>) -> bool {
    let Some(document) = html_document() else {
        return false;
    };
    let (host, secure) = page_address();
    let _ = document.set_cookie(&core_theme::own_cookie_header(own, &host, secure));
    read_stored_theme().own == own.map(ThemeChoice::from)
}

/// The 0.3 `localStorage` word under `key` as a choice, if one is there.
pub(crate) fn legacy_theme(key: &str) -> Option<ThemeChoice> {
    let stored = local_storage()?.get_item(key).ok()??;
    core_theme::legacy_choice(&stored)
}

/// Removes the 0.3 `localStorage` word under `key`.
pub(crate) fn forget_legacy_theme(key: &str) {
    if let Some(storage) = local_storage() {
        let _ = storage.remove_item(key);
    }
}

/// Writes `word` under the 0.3 `localStorage` key: the memory of a browser that refuses
/// cookies.
pub(crate) fn store_legacy_theme(key: &str, word: &str) {
    if let Some(storage) = local_storage() {
        let _ = storage.set_item(key, word);
    }
}

/// Moves the choice 0.3's `ThemeSwitch` remembered under `key` (`localStorage`, one key per
/// app) into the `aba_theme` cookie, once: only while no cookie exists, and the key is removed
/// when the cookie was kept. The moved choice, if one was moved. `aba-boot.js` does the same
/// before the first paint when its tag names the key (`data-legacy-key`); an app calls this
/// before [`provide_theme`](super::provide_theme) when it has no boot script.
pub fn migrate_legacy_theme(key: &str) -> Option<ThemeChoice> {
    if read_theme_cookie().is_some() {
        return None;
    }
    let choice = legacy_theme(key)?;
    if write_theme_cookie(choice) {
        forget_legacy_theme(key);
    }
    Some(choice)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_a_browser_nothing_is_read_or_written() {
        assert_eq!(read_theme_cookie(), None);
        assert!(!write_theme_cookie(ThemeChoice::NONE));
        assert_eq!(migrate_legacy_theme("planner.theme"), None);
        assert_eq!(legacy_theme("planner.theme"), None);
        store_legacy_theme("planner.theme", "dark");
        forget_legacy_theme("planner.theme");
    }
}

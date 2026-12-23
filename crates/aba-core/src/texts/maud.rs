//! Texts that only a server-rendered page writes (a maud twin otherwise
//! uses the same table as its Leptos widget, so both say the same). Add a key per text
//! (`key: "English", "Deutsch";`).
//!
//! In 0.4.0 no twin writes a text of its own: the spinner, the error box and the message pages
//! read `existing` and `flows`, the star rating reads `widgets`, the theme picker reads `themes`.
//! `send` is the label of a plain form's submit button, for an app's form page.
//!
//! The offline page of the kit's service worker (`aba_kit::pwa`, also the gallery's `pwa` page)
//! reads the keys `offline_*`, `not_saved` and `reload`: the tailnet wording and the public
//! wording, the line a form that was sent offline adds, and the link back.

crate::strings! {
    /// The texts only the maud twins write.
    Maud {
        send: "Send", "Senden";
        offline_title: "Offline", "Offline";
        offline_tailnet: "{app} runs on abaserver and is reachable only over Tailscale. Turn Tailscale on, then reload.", "{app} läuft auf abaserver und ist nur über Tailscale erreichbar. Tailscale einschalten, dann die Seite neu laden.";
        offline_public: "Check the connection, then reload.", "Verbindung prüfen, dann die Seite neu laden.";
        not_saved: "Not saved. The change was not sent.", "Nicht gespeichert. Die Änderung wurde nicht gesendet.";
        reload: "Reload", "Neu laden";
        page_stale: "Not updated for {n} minutes", "Seit {n} Minuten nicht aktualisiert";
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("maud", super::ENTRIES);
    }
}

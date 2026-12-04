//! Owner: W3 (flows). The built-in texts of the flows: app frame, settings sections, confirm
//! inline, editor frame and discard bar, load view, message pages, offline note, keyboard
//! shortcuts, image picker. Add a key per text a flow writes itself
//! (`key: "English", "Deutsch";`). The foundation put in the keys the markup contract's fixtures
//! use; the maud twins (W4) read the message pages' keys, so those keys stay (their words may
//! change).

crate::strings! {
    /// The texts of the flows.
    Flows {
        sure: "Sure?", "Sicher?";
        not_found_title: "Not found", "Nicht gefunden";
        not_found_text: "This page does not exist.", "Diese Seite gibt es nicht.";
        fault_title: "Something went wrong", "Etwas ist schiefgegangen";
        fault_text: "Please try again in a moment.", "Bitte versuche es gleich noch einmal.";
        no_access_title: "No access", "Kein Zugriff";
        no_access_text: "This page is not open to you.", "Diese Seite ist für dich nicht freigegeben.";
        to_start: "To the start page", "Zur Startseite";
        gone_text: "It may have been deleted.", "Es wurde vielleicht gelöscht.";
        offline: "Offline. Changes are kept and sent when the connection is back.", "Offline. Änderungen bleiben erhalten und werden gesendet, sobald die Verbindung zurück ist.";
        try_now: "Try now", "Jetzt versuchen";
        unsaved: "Unsaved changes", "Ungespeicherte Änderungen";
        discard: "Discard", "Verwerfen";
        save: "Save", "Speichern";
        keys: "Keys:", "Tasten:";
        language: "Language", "Sprache";
        about: "About", "Über";
        version: "Version", "Version";
        build: "Build", "Build";
        data: "Data", "Daten";
        data_text: "A file with everything, to keep or to move to another device.", "Eine Datei mit allem, zum Aufheben oder für ein anderes Gerät.";
        export: "Export", "Exportieren";
        import: "Import", "Importieren";
        delete_all: "Delete everything", "Alles löschen";
        delete_all_text: "Deletes every entry on this device. This cannot be undone.", "Löscht jeden Eintrag auf diesem Gerät. Das lässt sich nicht rückgängig machen.";
        safety_copy: "Download a safety copy first", "Vorher eine Sicherungskopie herunterladen";
        really_delete_all: "Really delete everything?", "Wirklich alles löschen?";
        continue_: "Continue", "Weiter";
        choose_picture: "Choose a picture", "Bild auswählen";
        choose_another: "Choose another", "Anderes Bild wählen";
        remove: "Remove", "Entfernen";
        preview: "Preview", "Vorschau";
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("flows", super::ENTRIES);
    }
}

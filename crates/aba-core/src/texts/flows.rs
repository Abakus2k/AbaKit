//! The built-in texts of the flows: app frame, settings sections, confirm
//! inline, editor frame and discard bar, load view, message pages, offline note, keyboard
//! shortcuts, image picker. Add a key per text a flow writes itself
//! (`key: "English", "Deutsch";`). The markup contract's fixtures
//! use these keys; the maud twin reads the message pages' keys, so those keys stay (their words may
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
        /// The discard bar after a way out (a link, the back gesture) was held back.
        leave_first: "Leave without saving? Discard the changes or save them first.", "Ohne Speichern verlassen? Verwirf die Änderungen oder speichere sie vorher.";
        keys: "Keys:", "Tasten:";
        /// The name of the Space bar on a key cap.
        key_space: "Space", "Leertaste";
        /// The name of the Enter key on a key cap.
        key_enter: "Enter", "Eingabe";
        language: "Language", "Sprache";
        about: "About", "Über";
        version: "Version", "Version";
        build: "Build", "Build";
        data: "Data", "Daten";
        data_text: "A file with everything, to keep or to move to another device.", "Eine Datei mit allem, zum Aufheben oder für ein anderes Gerät.";
        export: "Export", "Exportieren";
        import: "Import", "Importieren";
        /// An import file that the browser could not read.
        import_failed: "The file could not be read.", "Die Datei ließ sich nicht lesen.";
        delete_all: "Delete everything", "Alles löschen";
        delete_all_text: "Deletes every entry on this device. This cannot be undone.", "Löscht jeden Eintrag auf diesem Gerät. Das lässt sich nicht rückgängig machen.";
        safety_copy: "Download a safety copy first", "Vorher eine Sicherungskopie herunterladen";
        really_delete_all: "Really delete everything?", "Wirklich alles löschen?";
        continue_: "Continue", "Weiter";
        /// The second confirmation's heading (a sheet).
        delete_all_final: "Delete everything for good", "Endgültig alles löschen";
        /// The word the second confirmation asks to type.
        delete_all_word: "DELETE", "LÖSCHEN";
        delete_all_type: "Type {word} to delete every entry. There is no way back.", "Gib {word} ein, um jeden Eintrag zu löschen. Es gibt keinen Weg zurück.";
        delete_all_type_label: "Type {word}", "{word} eingeben";
        /// The safety copy failed: nothing was deleted.
        safety_copy_failed: "The safety copy could not be made, so nothing was deleted: {reason}", "Die Sicherungskopie ließ sich nicht erstellen, darum wurde nichts gelöscht: {reason}";
        choose_picture: "Choose a picture", "Bild auswählen";
        choose_another: "Choose another", "Anderes Bild wählen";
        remove: "Remove", "Entfernen";
        preview: "Preview", "Vorschau";
        picture_too_large: "The picture is larger than {size}.", "Das Bild ist größer als {size}.";
        not_a_picture: "This file is not a picture.", "Diese Datei ist kein Bild.";
        /// The image picker's camera button (0.5.0).
        take_photo: "Take a photo", "Foto aufnehmen";
        /// For Markdown: what a screen reader hears after a link that opens a new tab.
        opens_in_new_tab: "(opens in a new tab)", "(öffnet in einem neuen Tab)";
        /// What a screen reader hears before a done item of a Markdown task list (its checkbox
        /// is hidden from it: a disabled checkbox without a name is an unlabelled control).
        task_done: "Done:", "Erledigt:";
        /// The same before an open item.
        task_open: "Open:", "Offen:";
        /// The offline note on one line (0.13.0): true for every app, also one that keeps nothing.
        offline_line: "You are offline.", "Du bist offline.";
        /// What a screen reader hears when that line goes.
        online_again: "You are online again.", "Du bist wieder online.";
        /// The usage log's section and page (0.13.0).
        log_title: "Usage log", "Nutzungsprotokoll";
        log_start: "Start recording", "Aufzeichnen starten";
        log_stop: "Stop recording", "Aufzeichnen beenden";
        log_where: "On this device, in every app here.", "Auf diesem Gerät, in jeder App hier.";
        log_where_pc: "On this computer, in every app that runs on it.", "Auf diesem Computer, in jeder App, die darauf läuft.";
        log_what: "Which buttons you press and where they are, which pages and windows open, how far you scroll, how long things take. Never what you type, never what stands on the screen.", "Welche Knöpfe du drückst und wo sie sind, welche Seiten und Fenster aufgehen, wie weit du scrollst, wie lange etwas dauert. Nie, was du tippst, nie, was auf dem Bildschirm steht.";
        log_today: "{n} lines today", "{n} Zeilen heute";
        log_today_one: "{n} line today", "{n} Zeile heute";
        log_last: "last at {time}", "zuletzt um {time}";
        log_waiting: "{n} waiting", "{n} warten";
        log_waiting_one: "{n} waiting", "{n} wartet";
        log_send: "Send now", "Jetzt senden";
        log_sent: "Sent.", "Gesendet.";
        log_kept: "No connection. The lines are kept.", "Keine Verbindung. Die Zeilen bleiben erhalten.";
        log_off: "The server takes nothing now. The lines are kept.", "Der Server nimmt nichts an. Die Zeilen bleiben erhalten.";
        log_not_switched: "Not switched. Nothing has changed.", "Nicht umgeschaltet. Nichts hat sich geändert.";
        log_page: "Log and export", "Protokoll und Export";
        log_lines: "My last 50 lines", "Meine letzten 50 Zeilen";
        log_delete_app: "Delete this app's log", "Protokoll dieser App löschen";
        log_delete_all: "Delete the log of every app", "Protokoll aller Apps löschen";
        log_elsewhere: "Recording is on. The switch is in another app on this device.", "Die Aufzeichnung ist an. Der Schalter ist in einer anderen App auf diesem Gerät.";
        log_not_you: "Recording is not available for this account.", "Für dieses Konto gibt es keine Aufzeichnung.";
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("flows", super::ENTRIES);
    }
}

//! The texts of the tools around live values (0.10.0): the scrubber, the shared chart cursor, the
//! device's sensors, sounds, the screen, the log, the check list, the QR code. Add a key per text
//! (`key: "English", "Deutsch";`).

crate::strings! {
    /// The texts of the tools around live values.
    Tools {
        /// A scrubber: its buttons and the selected part.
        previous_mark: "Previous event", "Vorheriges Ereignis";
        next_mark: "Next event", "Nächstes Ereignis";
        start_here: "Start here", "Anfang hier";
        end_here: "End here", "Ende hier";
        clear_range: "Clear the selection", "Auswahl löschen";
        selected: "Selected: {first} to {last}", "Ausgewählt: {first} bis {last}";
        nothing_selected: "Nothing selected", "Nichts ausgewählt";
        /// Charts with one cursor: the bar that zooms them.
        time_shown: "Time shown", "Gezeigte Zeit";
        from_to: "{first} to {last}", "{first} bis {last}";
        earlier: "Earlier", "Früher";
        later: "Later", "Später";
        cursor_keys: "Left and right arrow keys read the values, plus and minus zoom, 0 shows everything.", "Pfeiltasten links und rechts lesen die Werte, Plus und Minus zoomen, 0 zeigt alles.";
        /// A sensor of the device (`aba_ui::AccessState`).
        access_not_asked: "Not switched on.", "Nicht eingeschaltet.";
        access_asking: "Waiting for the device …", "Warte auf das Gerät …";
        access_granted: "On.", "Eingeschaltet.";
        access_refused: "Refused. Allow it for this page in the browser's settings, then press again.", "Abgelehnt. Erlaube es für diese Seite in den Einstellungen des Browsers und drücke noch einmal.";
        access_unavailable: "This device does not give it.", "Dieses Gerät liefert das nicht.";
        access_not_secure: "Only possible on a page with a secure address (https).", "Nur auf einer Seite mit sicherer Adresse (https) möglich.";
        accurate_to: "Accurate to {accuracy}.", "Genau auf {accuracy}.";
        /// Sound cues.
        sound: "Sound", "Ton";
        volume: "Volume", "Lautstärke";
        test_sound: "Test the sound", "Ton testen";
        sound_waiting: "The browser plays nothing until a button was pressed: test the sound once.", "Der Browser spielt nichts, bevor ein Knopf gedrückt wurde: Teste den Ton einmal.";
        sound_unavailable: "This browser plays no sounds.", "Dieser Browser spielt keine Töne.";
        /// The screen that stays on, and the full screen.
        keep_awake: "Keep the screen on", "Bildschirm anlassen";
        awake_off: "The screen may turn off.", "Der Bildschirm kann ausgehen.";
        awake_held: "The screen stays on.", "Der Bildschirm bleibt an.";
        awake_refused: "The browser refuses to keep the screen on (a low battery, or power saving).", "Der Browser lässt den Bildschirm nicht an (wenig Akku oder Stromsparen).";
        awake_unavailable: "This browser cannot keep the screen on.", "Dieser Browser kann den Bildschirm nicht anlassen.";
        full_screen_refused: "The browser refused the full screen.", "Der Browser hat das Vollbild abgelehnt.";
        full_screen_unavailable: "This browser has no full screen for pages.", "Dieser Browser hat kein Vollbild für Seiten.";
        /// A log's last lines.
        filter_lines: "Filter the lines", "Zeilen filtern";
        log_paused_one: "Paused, {n} new line", "Angehalten, {n} neue Zeile";
        log_paused_other: "Paused, {n} new lines", "Angehalten, {n} neue Zeilen";
        log_behind: "Not at the newest line", "Nicht bei der neuesten Zeile";
        log_newest: "To the newest line", "Zur neuesten Zeile";
        log_empty: "No lines yet.", "Noch keine Zeilen.";
        log_no_match: "No line matches the filter.", "Keine Zeile passt zum Filter.";
        /// A check list.
        items_left_one: "{n} of {all} left", "Noch {n} von {all}";
        items_left_other: "{n} of {all} left", "Noch {n} von {all}";
        all_ticked: "All {all} done", "Alle {all} erledigt";
        reset_list: "Start over", "Von vorn beginnen";
        reset_question: "Take back every tick?", "Alle Haken zurücknehmen?";
        /// A QR code.
        qr_code: "QR code: {label}", "QR-Code: {label}";
        copy: "Copy", "Kopieren";
        copied: "Copied", "Kopiert";
        copy_failed: "Not copied: select the text and copy it.", "Nicht kopiert: Markiere den Text und kopiere ihn.";
        qr_too_long: "This text is too long for a QR code.", "Dieser Text ist zu lang für einen QR-Code.";
        /// The high legibility mode.
        legible: "Large and strong", "Groß und kräftig";
        legible_help: "Thicker lines and larger small text, for reading in bright sun.", "Dickere Linien und größere kleine Schrift, zum Lesen in der Sonne.";
        /// Charts with one cursor (0.11.0): the bar's button that follows the values, and the one
        /// that puts the cursor away.
        follow_newest: "Stay at the newest", "Beim Neuesten bleiben";
        cursor_close: "Put the cursor away", "Zeiger wegnehmen";
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("tools", super::ENTRIES);
    }
}

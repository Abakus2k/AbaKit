//! The texts of the live displays (0.10.0): the words of a value's state, its trend and its
//! extremes. Add a key per text (`key: "English", "Deutsch";`).

crate::strings! {
    /// The texts of the live displays.
    Live {
        /// The states of a shown value (`aba_core::live::LiveState`).
        normal: "Normal", "Normal";
        caution: "Caution", "Vorsicht";
        warning: "Warning", "Warnung";
        stale: "Stale", "Veraltet";
        no_data: "No data", "Keine Daten";
        /// The states of a lamp (`aba_core::live::LampState`), beside caution and warning.
        off: "Off", "Aus";
        ok: "OK", "OK";
        unknown: "Unknown", "Unbekannt";
        /// How long a lamp has been in its state.
        for_time: "for {time}", "seit {time}";
        /// The states of a timeline's step (`aba_core::timeline::StepState`).
        waiting: "Waiting", "Wartet";
        current: "Current", "Aktuell";
        done: "Done", "Erledigt";
        overdue: "Overdue", "Überfällig";
        skipped: "Skipped", "Übersprungen";
        /// Beside a step that happened at another time than planned.
        planned: "planned {time}", "geplant {time}";
        /// Under a button that acts after it was held ("1.5 s").
        hold_for: "Hold for {time}", "{time} gedrückt halten";
        /// The question when such a button was clicked without a press (a screen reader's click).
        hold_question: "Do you want to do this now?", "Jetzt ausführen?";
        /// The picture viewer: its buttons, and what it shows without a picture.
        previous_picture: "Previous picture", "Vorheriges Bild";
        next_picture: "Next picture", "Nächstes Bild";
        full_screen: "Full screen", "Vollbild";
        zoom_in: "Zoom in", "Vergrößern";
        zoom_out: "Zoom out", "Verkleinern";
        no_pictures: "No pictures", "Keine Bilder";
        /// The words a screen reader reads for the trend's arrow.
        rising: "rising", "steigend";
        falling: "falling", "fallend";
        steady: "steady", "gleichbleibend";
        /// The lowest and the highest value seen, under the number.
        lowest: "Min {value}", "Min. {value}";
        highest: "Max {value}", "Max. {value}";
        /// What is said when a state changes: the value's name and the word.
        changed: "{name}: {state}", "{name}: {state}";
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("live", super::ENTRIES);
    }
}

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
        /// A step that happened and is bad (0.11.0).
        problem: "Problem", "Störung";
        /// Beside a step that happened at another time than planned.
        planned: "planned {time}", "geplant {time}";
        /// Under a button that acts after it was held ("1.5 s").
        hold_for: "Hold for {time}", "{time} gedrückt halten";
        /// The same for a button that a key holds from anywhere on the page.
        hold_or_key: "Hold for {time}, here or with the key {key}", "{time} gedrückt halten, hier oder mit der Taste {key}";
        /// Over an open sheet, while a key holds a button that the sheet covers (0.13.0).
        hold_over: "Held with the key {key}. Let go to stop.", "Mit der Taste {key} gehalten. Loslassen bricht ab.";
        /// The question when such a button was clicked without a press (a screen reader's click).
        hold_question: "Do you want to do this now?", "Jetzt ausführen?";
        /// The picture viewer: its buttons, and what it shows without a picture.
        previous_picture: "Previous picture", "Vorheriges Bild";
        next_picture: "Next picture", "Nächstes Bild";
        full_screen: "Full screen", "Vollbild";
        zoom_in: "Zoom in", "Vergrößern";
        zoom_out: "Zoom out", "Verkleinern";
        no_pictures: "No pictures", "Keine Bilder";
        /// The full screen's link that keeps the shown picture (0.11.0).
        save_picture: "Save picture", "Bild speichern";
        /// The compass, short and in full (`aba_core::bearing`).
        n: "N", "N";
        ne: "NE", "NO";
        e: "E", "O";
        se: "SE", "SO";
        s: "S", "S";
        sw: "SW", "SW";
        w: "W", "W";
        nw: "NW", "NW";
        north: "north", "Norden";
        northeast: "northeast", "Nordosten";
        east: "east", "Osten";
        southeast: "southeast", "Südosten";
        south: "south", "Süden";
        southwest: "southwest", "Südwesten";
        west: "west", "Westen";
        northwest: "northwest", "Nordwesten";
        /// The bearing pointer: what it says in the place of a direction, and what up means.
        no_target: "No target", "Kein Ziel";
        no_position: "Own position unknown", "Eigene Position unbekannt";
        arrived: "Arrived", "Angekommen";
        north_up: "North is up", "Norden ist oben";
        ahead: "Straight ahead", "Geradeaus";
        to_the_right: "{angle} to the right", "{angle} nach rechts";
        to_the_left: "{angle} to the left", "{angle} nach links";
        /// The ground track: its origin, what it shows without one, and its summary.
        origin: "Origin", "Ursprung";
        no_origin: "No position yet.", "Noch keine Position.";
        only_origin: "Only the origin is known.", "Nur der Ursprung ist bekannt.";
        track_now: "Newest position", "Neueste Position";
        away: "{distance} {way} of {origin}", "{distance} in Richtung {way} ab {origin}";
        at_origin: "at {origin}", "bei {origin}";
        doubt: "Circle of doubt: {radius} around a place {place}.", "Unsicherheitskreis: {radius} um einen Ort {place}.";
        /// The ground track's areas, its cloud of dots and its moving marks (0.11.0).
        area: "Area {label}: {place}.", "Fläche {label}: {place}.";
        old_note: "(old)", "(veraltet)";
        dots_one: "{n} dot.", "{n} Punkt.";
        dots_other: "{n} dots.", "{n} Punkte.";
        moving_one: "{n} moving mark.", "{n} bewegtes Zeichen.";
        moving_other: "{n} moving marks.", "{n} bewegte Zeichen.";
        moving_old: "{n} of them old.", "{n} davon veraltet.";
        /// A plot that is moved (a map, a chart's zoom): the button that shows everything again,
        /// and what the keys do.
        show_all: "Show everything", "Alles zeigen";
        map_keys: "Arrow keys move the map, plus and minus zoom, 0 shows everything.", "Pfeiltasten verschieben die Karte, Plus und Minus zoomen, 0 zeigt alles.";
        /// The words a screen reader reads for the trend's arrow.
        rising: "rising", "steigend";
        falling: "falling", "fallend";
        steady: "steady", "gleichbleibend";
        /// The words of a light for an answer (0.12.0), where the app gives none.
        yes: "Yes", "Ja";
        no: "No", "Nein";
        not_known: "Not known", "Nicht bekannt";
        /// The lowest and the highest value seen, under the number.
        lowest: "Min {value}", "Min. {value}";
        highest: "Max {value}", "Max. {value}";
        /// What is said when a state changes: the value's name and the word.
        changed: "{name}: {state}", "{name}: {state}";
        /// The sentence that stands for a side view (`aba_core::sideview`).
        side_of: "Side view: {title}.", "Seitenansicht: {title}.";
        side_length: "{length} long.", "{length} lang.";
        side_from_tip: "Places are measured from the tip.", "Die Stellen zählen ab der Spitze.";
        side_mark: "{name} at {place}.", "{name} bei {place}.";
        side_between: "{a} to {b}: {distance}.", "{a} bis {b}: {distance}.";
        side_empty: "No drawing", "Keine Zeichnung";
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("live", super::ENTRIES);
    }
}

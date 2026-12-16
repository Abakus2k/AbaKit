//! The texts of the data widgets (Stat, FilterBar, MonthStepper, RangePresets, DayGroups).
//! Add a key per text (`key: "English", "Deutsch";`).

crate::strings! {
    /// The texts of the data widgets.
    Data {
        /// The name of a sticky filter bar.
        filters: "Filters", "Filter";
        /// MonthStepper's two links or buttons.
        previous_month: "Previous month", "Vorheriger Monat";
        next_month: "Next month", "Nächster Monat";
        /// The name of a MonthStepper (its group) and of the month list inside it.
        month: "Month", "Monat";
        /// The default name of RangePresets (the group of the time ranges).
        range: "Time range", "Zeitraum";
        /// FileDrop's and FileButton's default labels (0.6.0).
        drop_file: "Drop a file here or choose one", "Datei hierher ziehen oder auswählen";
        drop_files: "Drop files here or choose them", "Dateien hierher ziehen oder auswählen";
        choose_file: "Choose a file", "Datei auswählen";
        /// The size limit under a FileDrop's label.
        file_limit: "Up to {size}", "Bis zu {size}";
        /// What a FileDrop says while it reads the files it was given.
        file_reading: "Reading the file…", "Datei wird gelesen …";
        file_too_large: "{name} is larger than {size}.", "{name} ist größer als {size}.";
        file_wrong_type: "{name} is not a type this accepts.", "{name} hat keinen passenden Dateityp.";
        file_unreadable: "{name} could not be read.", "{name} ließ sich nicht lesen.";
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("data", super::ENTRIES);
    }
}

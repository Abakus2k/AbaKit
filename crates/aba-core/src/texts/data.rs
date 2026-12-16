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
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("data", super::ENTRIES);
    }
}

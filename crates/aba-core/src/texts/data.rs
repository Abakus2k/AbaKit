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
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("data", super::ENTRIES);
    }
}

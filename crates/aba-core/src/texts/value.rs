//! The texts of the value widgets (Delta, MoneyText) and of `aba_core::format`. Add a key per
//! text (`key: "English", "Deutsch";`).

crate::strings! {
    /// The texts of the value widgets.
    Value {
        /// The words a screen reader reads beside a change's arrow ("up 2.1 percent").
        up: "up {value}", "plus {value}";
        down: "down {value}", "minus {value}";
        unchanged: "unchanged", "unverändert";
        /// The unit word after a percent change in the words ("up 2.1 percent").
        percent_word: "percent", "Prozent";
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("value", super::ENTRIES);
    }
}

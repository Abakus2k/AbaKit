//! Owner: W2 (new widgets). The built-in texts of the new widgets: buttons, chips, progress,
//! empty state, notice, rating, heart, image fallback, slider, table. Add a key per text a
//! widget writes itself (`key: "English", "Deutsch";`).

crate::strings! {
    /// The texts of the new widgets.
    Widgets {
        remove: "Remove", "Entfernen";
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("widgets", super::ENTRIES);
    }
}

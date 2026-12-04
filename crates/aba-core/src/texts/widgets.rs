//! Owner: W2 (new widgets). The built-in texts of the new widgets: buttons, chips, progress,
//! empty state, notice, rating, heart, image fallback, slider, table. Add a key per text a
//! widget writes itself (`key: "English", "Deutsch";`). The foundation put in the keys the
//! markup contract's fixtures use; the maud twins (W4) read them too, so a key stays (its words
//! may change).

crate::strings! {
    /// The texts of the new widgets.
    Widgets {
        remove: "Remove", "Entfernen";
        remove_item: "Remove {item}", "{item} entfernen";
        rating: "Rating", "Bewertung";
        star_one: "{n} star", "{n} Stern";
        star_other: "{n} stars", "{n} Sterne";
        stars_of: "{n} of {max} stars", "{n} von {max} Sternen";
        favourite: "Favourite", "Favorit";
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("widgets", super::ENTRIES);
    }
}

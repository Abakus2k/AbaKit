//! The built-in texts of the new widgets: buttons, chips, progress,
//! empty state, notice, rating, heart, image fallback, slider, table. Add a key per text a
//! widget writes itself (`key: "English", "Deutsch";`). The
//! markup contract's fixtures use these keys; the maud twin reads them too, so a key stays (its words
//! may change).
//!
//! Where each key is read:
//!
//! | Key | Widget |
//! |---|---|
//! | `remove_item` | `RemovableChips`: the name and tooltip of a chip's x |
//! | `rating`, `star_one`, `star_other` | `StarRating`: the legend and the name of each star |
//! | `rating_clear_hint` | `StarRating` with `clearable` (0.5.0): the stars' description, how to take the rating back |
//! | `stars_of` | `Stars`: the name of a shown rating |
//! | `favourite` | `Heart`: the name and tooltip |
//! | `percent` | `ProgressBar`: the value text when the app gives none |
//! | `highlighted` | `Chips` with `highlighted` (0.7.0): the word a screen reader reads after a highlighted chip, when the app names none |
//! | `no_rows` | `DataTable`: the line of a table without rows |
//! | `dock_label` | `Dock` (0.7.0): the panel's name when the app gives none |
//! | `load_more`, `loading_more` | `ScrollMore` (0.8.0): the quiet button's text, and its text while a load runs |
//! | `load_more_failed` | `ScrollMore` with `failed` (0.11.0): what a screen reader hears when a load did not work |
//! | `previous`, `next`, `position` | `Sheet` with a pager (0.8.0): the arrows' names, and the "{i} of {n}" between them |
//! | `more_actions` | `ActionMenu` (0.9.0): the trigger's name and tooltip when the app names none |
//! | `avatar_more` | `AvatarStack` (0.9.0): the name of the `+n` counter, "{n} more" |
//! | `badge_waiting` | `IconButton` with `badge` (0.11.0): the words of the count in the button's name when the app gives none |
//! | `back_to` | `PageHead` with `back` (0.13.0): the name of the way back, whose visible word is the parent screen's name alone |
//!
//! `remove` is the bare word, for an app's own use next to a widget.

crate::strings! {
    /// The texts of the new widgets.
    Widgets {
        remove: "Remove", "Entfernen";
        remove_item: "Remove {item}", "{item} entfernen";
        rating: "Rating", "Bewertung";
        star_one: "{n} star", "{n} Stern";
        star_other: "{n} stars", "{n} Sterne";
        rating_clear_hint: "Choose the same star again to clear the rating.",
            "Denselben Stern noch einmal wählen, um die Bewertung zu entfernen.";
        stars_of: "{n} of {max} stars", "{n} von {max} Sternen";
        favourite: "Favourite", "Favorit";
        percent: "{n}\u{a0}%", "{n}\u{a0}%";
        highlighted: "highlighted", "hervorgehoben";
        no_rows: "Nothing to show", "Nichts zu zeigen";
        dock_label: "Pinned panel", "Angeheftetes Panel";
        load_more: "Load more", "Mehr laden";
        loading_more: "Loading \u{2026}", "L\u{e4}dt \u{2026}";
        load_more_failed: "Loading more did not work.", "Mehr laden hat nicht geklappt.";
        previous: "Previous", "Vorheriger";
        next: "Next", "N\u{e4}chster";
        position: "{i} of {n}", "{i} von {n}";
        more_actions: "More actions", "Weitere Aktionen";
        avatar_more: "{n} more", "{n} weitere";
        badge_waiting: "{n} waiting", "{n} wartend";
        back_to: "Back to {name}", "Zurück zu {name}";
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("widgets", super::ENTRIES);
    }

    #[test]
    fn a_percentage_keeps_its_number_and_sign_together() {
        for table in [&super::EN, &super::DE] {
            assert_eq!(crate::fill(table.percent, &[("n", "30")]), "30\u{a0}%");
        }
    }

    #[test]
    fn the_browse_texts_say_what_they_do() {
        let (en, de) = (&super::EN, &super::DE);
        assert_eq!((en.load_more, de.load_more), ("Load more", "Mehr laden"));
        assert_eq!(
            (en.loading_more, de.loading_more),
            ("Loading \u{2026}", "L\u{e4}dt \u{2026}")
        );
        assert_eq!((en.previous, de.previous), ("Previous", "Vorheriger"));
        assert_eq!((en.next, de.next), ("Next", "N\u{e4}chster"));
        assert_eq!(
            crate::fill(en.position, &[("i", "3"), ("n", "40")]),
            "3 of 40"
        );
        assert_eq!(
            crate::fill(de.position, &[("i", "3"), ("n", "40")]),
            "3 von 40"
        );
    }

    #[test]
    fn the_menu_trigger_has_a_name_in_both_languages() {
        let (en, de) = (&super::EN, &super::DE);
        assert_eq!(
            (en.more_actions, de.more_actions),
            ("More actions", "Weitere Aktionen")
        );
    }

    #[test]
    fn the_rating_texts_count() {
        let en = &super::EN;
        assert_eq!(crate::plural(1, en.star_one, en.star_other), "1 star");
        assert_eq!(crate::plural(3, en.star_one, en.star_other), "3 stars");
        let de = &super::DE;
        assert_eq!(crate::plural(1, de.star_one, de.star_other), "1 Stern");
        assert_eq!(crate::plural(2, de.star_one, de.star_other), "2 Sterne");
    }
}

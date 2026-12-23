//! The built-in texts of the widgets aba-ui had in 0.3: toasts,
//! sheet, confirm sheet, spinner, error box, search field, stepper, tabs, fields (the number
//! field's whole-number error, 0.4.1) and the shell.
//! The English words are the 0.3 defaults. Every widget reads them through the language context
//! (`aba_ui::text_or`); a text prop the app passes overrides the built-in one. aba-kit's maud
//! shell reads `skip_to_content` and `main_navigation` too (its language test compares them).

crate::strings! {
    /// The texts of the existing widgets.
    Existing {
        loading: "Loading …", "Lädt …";
        retry: "Try again", "Erneut versuchen";
        close: "Close", "Schließen";
        confirm: "Confirm", "Bestätigen";
        cancel: "Cancel", "Abbrechen";
        dismiss: "Dismiss", "Ausblenden";
        clear_search: "Clear search", "Suche leeren";
        decrease: "Decrease", "Weniger";
        increase: "Increase", "Mehr";
        skip_to_content: "Skip to content", "Zum Inhalt springen";
        main_navigation: "Main navigation", "Hauptnavigation";
        nav_more: "More", "Mehr";
        /// The word of the settings entry (0.13.0).
        nav_settings: "Settings", "Einstellungen";
        tab_marked: "(marked)", "(markiert)";
        whole_number: "Enter a whole number, without a comma or point.", "Bitte eine ganze Zahl eingeben, ohne Komma oder Punkt.";
        range_between: "Between {min} and {max}.", "Zwischen {min} und {max}.";
        range_at_least: "At least {min}.", "Mindestens {min}.";
        range_at_most: "At most {max}.", "Höchstens {max}.";
        /// The box of a colour field that leaves the colour to the app (0.9.0).
        color_automatic: "Automatic", "Automatisch";
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("existing", super::ENTRIES);
    }

    #[test]
    fn the_shell_keys_stay() {
        // aba-kit's maud shell reads these two (src/language.rs); they never go.
        assert_eq!(super::EN.skip_to_content, "Skip to content");
        assert_eq!(super::DE.main_navigation, "Hauptnavigation");
    }
}

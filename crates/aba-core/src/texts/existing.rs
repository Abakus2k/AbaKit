//! Owner: W1 (existing widgets). The built-in texts of the widgets aba-ui had in 0.3: toasts,
//! sheet, confirm sheet, spinner, error box, search field, stepper, fields and the shell. The
//! English words are the 0.3 defaults; the widgets read them through the language context
//! once W1 switches them over (their English-only props become optional overrides).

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
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("existing", super::ENTRIES);
    }
}

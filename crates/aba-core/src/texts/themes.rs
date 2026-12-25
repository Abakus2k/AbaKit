//! The texts of the theme picker (and of 0.3's ThemeSwitch): the schemes and
//! the palettes, and the theme page aba-kit serves at `/aba/theme`. Add a key per text
//! (`key: "English", "Deutsch";`). The markup contract's fixture
//! uses these keys; the maud twin reads them too, so a key stays (its words may change).

crate::strings! {
    /// The texts of the theme widgets.
    Themes {
        theme: "Theme", "Darstellung";
        scheme: "Scheme", "Modus";
        scheme_system: "System", "System";
        scheme_light: "Light", "Hell";
        scheme_dark: "Dark", "Dunkel";
        colours: "Colours", "Farben";
        palette_aba: "Green", "Grün";
        palette_ember: "Ember", "Glut";
        palette_ocean: "Ocean", "Ozean";
        palette_plum: "Plum", "Pflaume";
        palette_contrast: "High contrast", "Hoher Kontrast";
        /// A line an app may write over its picker; true whether or not the app has a theme of its own.
        applies_everywhere: "All Aba apps without an override", "Alle Aba-Apps ohne eigene Darstellung";
        /// The picker's switch: this app gets a theme of its own.
        own: "Override the Aba theme", "Aba-Darstellung überschreiben";
        /// What a pick changes while the switch is off.
        own_off: "Shared by all Aba apps", "Gilt für alle Aba-Apps";
        /// What a pick changes while the switch is on.
        own_on: "This app only", "Nur diese App";
        /// The theme page's way back to the page it was opened from.
        back: "Back", "Zurück";
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("themes", super::ENTRIES);
    }
}

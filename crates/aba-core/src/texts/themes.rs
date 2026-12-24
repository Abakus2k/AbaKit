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
        applies_everywhere: "The Aba theme applies to every app in this browser that has none of its own.", "Die Aba-Darstellung gilt für jede App in diesem Browser, die keine eigene hat.";
        /// The picker's switch: this app gets a theme of its own.
        own: "Override the Aba theme", "Aba-Darstellung überschreiben";
        /// What a pick changes while the switch is off.
        own_off: "All Aba apps share this theme.", "Alle Aba-Apps teilen diese Darstellung.";
        /// What a pick changes while the switch is on.
        own_on: "Only this app. The others keep the Aba theme.", "Nur diese App. Die anderen behalten die Aba-Darstellung.";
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

//! Owner: W5 (themes). The texts of the theme picker (and of 0.3's ThemeSwitch): the schemes and
//! the palettes, and the theme page aba-kit serves at `/aba/theme`. Add a key per text
//! (`key: "English", "Deutsch";`). The foundation put in the keys the markup contract's fixture
//! uses; the maud twin (W4) reads them too, so a key stays (its words may change).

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
        /// The line under the theme page's heading.
        applies_everywhere: "The choice applies to every app in this browser.", "Die Wahl gilt für jede App in diesem Browser.";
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

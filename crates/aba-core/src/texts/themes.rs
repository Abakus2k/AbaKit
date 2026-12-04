//! Owner: W5 (themes). The texts of the theme picker (and of 0.3's ThemeSwitch): the schemes and
//! the palettes. Add a key per text (`key: "English", "Deutsch";`).

crate::strings! {
    /// The texts of the theme widgets.
    Themes {
        theme: "Theme", "Darstellung";
        scheme_system: "System", "System";
        scheme_light: "Light", "Hell";
        scheme_dark: "Dark", "Dunkel";
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("themes", super::ENTRIES);
    }
}

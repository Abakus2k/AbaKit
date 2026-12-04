//! Owner: W4 (maud twins). Texts that only a server-rendered page writes (a maud twin otherwise
//! uses the same table as its Leptos widget, so both say the same). Add a key per text
//! (`key: "English", "Deutsch";`).
//!
//! In 0.4.0 no twin writes a text of its own: the spinner, the error box and the message pages
//! read `existing` and `flows`, the star rating reads `widgets`, the theme picker reads `themes`.
//! `send` is the label of a plain form's submit button, for an app's form page.

crate::strings! {
    /// The texts only the maud twins write.
    Maud {
        send: "Send", "Senden";
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("maud", super::ENTRIES);
    }
}

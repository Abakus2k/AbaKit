//! Owner: W4 (maud twins). Texts that only a server-rendered page writes (a maud twin otherwise
//! uses the same table as its Leptos widget, so both say the same). Add a key per text
//! (`key: "English", "Deutsch";`).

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

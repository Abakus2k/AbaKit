//! Owner: W3 (flows). The built-in texts of the flows: app frame, settings sections, confirm
//! inline, editor frame and discard bar, load view, message pages, offline note, keyboard
//! shortcuts, image picker. Add a key per text a flow writes itself
//! (`key: "English", "Deutsch";`).

crate::strings! {
    /// The texts of the flows.
    Flows {
        sure: "Sure?", "Sicher?";
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn complete() {
        crate::check_entries("flows", super::ENTRIES);
    }
}

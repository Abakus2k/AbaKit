//! The count on an icon button (0.11.0): what the badge shows and what the button is then called,
//! the same in both twins.

/// The largest number a badge writes out; a larger one reads "99+".
pub const MOST_SHOWN: u32 = 99;

/// What the badge shows for `count`: nothing for 0, "99+" above [`MOST_SHOWN`].
pub fn badge_text(count: u32) -> Option<String> {
    match count {
        0 => None,
        n if n > MOST_SHOWN => Some(format!("{MOST_SHOWN}+")),
        n => Some(n.to_string()),
    }
}

/// The accessible name of a button with a count: its `label` and `words` with `{n}` filled in
/// ("Make a picture, 3 waiting"), and only the `label` at 0. The number is the whole one, also
/// where the badge says "99+".
pub fn counted_name(label: &str, words: &str, count: u32) -> String {
    if count == 0 {
        return label.to_string();
    }
    let words = crate::fill(words, &[("n", &count.to_string())]);
    if words.trim().is_empty() {
        label.to_string()
    } else {
        format!("{label}, {words}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_badge_shows_nothing_at_zero_and_stops_at_ninety_nine() {
        assert_eq!(badge_text(0), None);
        assert_eq!(badge_text(1).as_deref(), Some("1"));
        assert_eq!(badge_text(99).as_deref(), Some("99"));
        assert_eq!(badge_text(100).as_deref(), Some("99+"));
        assert_eq!(badge_text(u32::MAX).as_deref(), Some("99+"));
    }

    #[test]
    fn the_name_carries_the_whole_number() {
        assert_eq!(counted_name("Make", "{n} waiting", 3), "Make, 3 waiting");
        assert_eq!(
            counted_name("Make", "{n} waiting", 250),
            "Make, 250 waiting"
        );
        assert_eq!(counted_name("Make", "{n} waiting", 0), "Make");
        assert_eq!(counted_name("Make", " ", 3), "Make");
    }
}

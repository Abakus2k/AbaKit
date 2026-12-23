//! Where the entries of the navigation go (0.13.0): one rule, which the Leptos shell and the maud
//! shell both take from here, so they cannot disagree.
//!
//! - The settings entry is drawn last, wherever it stands in the app's list, with a line above it in
//!   the side navigation. The first settings entry counts; later ones are left out.
//! - While anything is behind More, the settings entry is behind More too, as its last line: it
//!   ends the phone's bar or ends the More menu.
//! - With at most five places (an app asks for it): the places are the entries the app did not put
//!   behind More, plus one for the More tab if it put any there. Up to [`MAX_PLACES`] nothing
//!   changes. With more, the first four of those entries stay and every other one goes behind More.

/// Where the settings entry leads.
pub const SETTINGS_PATH: &str = "/settings";

/// How many places a phone's bar holds when an app asks for at most five.
pub const MAX_PLACES: usize = 5;

/// What the rule needs to know of one entry of the app's list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Entry {
    /// The app put it behind More itself.
    pub more: bool,
    /// It is the settings entry.
    pub settings: bool,
}

/// One drawn entry, in the order it is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    /// The entry's position in the app's list.
    pub index: usize,
    /// Behind More on a phone (a wide screen lists it like the others).
    pub more: bool,
    /// The line of the settings entry above it, in the side navigation.
    pub line: bool,
}

/// The entries in the order they are drawn, each in the bar or behind More (module doc).
/// `five` is the app's wish for at most five places.
pub fn places(entries: &[Entry], five: bool) -> Vec<Place> {
    let settings = entries.iter().position(|e| e.settings);
    let others = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| !e.settings)
        .map(|(index, _)| index);
    let mut drawn: Vec<Place> = others
        .chain(settings)
        .map(|index| Place {
            index,
            more: entries[index].more,
            line: false,
        })
        .collect();
    if five {
        let unmarked = drawn.iter().filter(|p| !p.more).count();
        let taken = unmarked + usize::from(unmarked < drawn.len());
        if taken > MAX_PLACES {
            let mut kept = 0;
            for place in drawn.iter_mut().filter(|p| !p.more) {
                // The More tab takes the last place.
                if kept == MAX_PLACES - 1 {
                    place.more = true;
                } else {
                    kept += 1;
                }
            }
        }
    }
    if settings.is_some() {
        let more = drawn.iter().any(|p| p.more);
        let count = drawn.len();
        if let Some(last) = drawn.last_mut() {
            last.more = more;
            last.line = count > 1;
        }
    }
    drawn
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `.` a plain entry, `m` one the app put behind More, `s` the settings entry, `S` the
    /// settings entry put behind More by the app.
    fn list(pattern: &str) -> Vec<Entry> {
        pattern
            .chars()
            .map(|c| Entry {
                more: c == 'm' || c == 'S',
                settings: c == 's' || c == 'S',
            })
            .collect()
    }

    /// The drawn entries: their positions, `|` and the positions behind More, `-` where the line
    /// stands.
    fn drawn(pattern: &str, five: bool) -> String {
        let places = places(&list(pattern), five);
        let side = |more: bool| {
            places
                .iter()
                .filter(|p| p.more == more)
                .map(|p| format!("{}{}", if p.line { "-" } else { "" }, p.index))
                .collect::<Vec<_>>()
                .join(" ")
        };
        format!("{}|{}", side(false), side(true))
    }

    #[test]
    fn up_to_five_places_nothing_changes() {
        assert_eq!(drawn("", true), "|");
        assert_eq!(drawn(".", true), "0|");
        assert_eq!(drawn(".....", true), "0 1 2 3 4|");
        // Four entries and a More tab are five places.
        assert_eq!(drawn("....mm", true), "0 1 2 3|4 5");
        assert_eq!(drawn("mm....", true), "2 3 4 5|0 1");
    }

    #[test]
    fn with_more_than_five_the_first_four_stay() {
        assert_eq!(drawn("......", true), "0 1 2 3|4 5");
        assert_eq!(drawn(".........", true), "0 1 2 3|4 5 6 7 8");
        // Five entries and one behind More are six places.
        assert_eq!(drawn(".....m", true), "0 1 2 3|4 5");
        // The app's own marks stay; an early one does not count among the first four.
        assert_eq!(drawn("m......", true), "1 2 3 4|0 5 6");
        // Without the wish the list stays as the app wrote it.
        assert_eq!(drawn(".........", false), "0 1 2 3 4 5 6 7 8|");
        // All marked: one place.
        assert_eq!(drawn("mmmmmm", true), "|0 1 2 3 4 5");
    }

    #[test]
    fn the_settings_entry_is_last_with_its_line() {
        for five in [false, true] {
            assert_eq!(drawn("s..", five), "1 2 -0|");
            assert_eq!(drawn(".s.", five), "0 2 -1|");
            assert_eq!(drawn("..s", five), "0 1 -2|");
            // Nothing above the only entry.
            assert_eq!(drawn("s", five), "0|");
        }
        // Missing: nothing is added.
        assert_eq!(drawn("...", true), "0 1 2|");
        // Five with settings stay five tabs.
        assert_eq!(drawn("s....", true), "1 2 3 4 -0|");
        // More than five: it ends the More menu.
        assert_eq!(drawn("s.....", true), "1 2 3 4|5 -0");
        assert_eq!(drawn(".....s...", true), "0 1 2 3|4 6 7 8 -5");
    }

    #[test]
    fn settings_is_behind_more_as_soon_as_anything_is() {
        for five in [false, true] {
            assert_eq!(drawn("s.m", five), "1|2 -0");
            assert_eq!(drawn(".ms", five), "0|1 -2");
        }
        // The app's own mark on the settings entry holds too.
        assert_eq!(drawn(".S.", false), "0 2|-1");
    }

    #[test]
    fn only_the_first_settings_entry_counts() {
        assert_eq!(drawn(".s.s", false), "0 2 -1|");
        assert_eq!(drawn("s.S", false), "1 -0|");
        // The one left out takes no place.
        assert_eq!(drawn("s....s", true), "1 2 3 4 -0|");
    }

    #[test]
    fn asking_again_changes_nothing() {
        for pattern in ["......", ".........", "s.....m", ".....m"] {
            let first = places(&list(pattern), true);
            let mut marked = list(pattern);
            for place in &first {
                marked[place.index].more = place.more;
            }
            assert_eq!(places(&marked, true), first, "{pattern}");
        }
    }
}

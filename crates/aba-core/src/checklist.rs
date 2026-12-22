//! Items ticked off by hand (0.10.0), one after the other or in any order: the rules of
//! `CheckList` of both twins. An item's tick is the time it was made.

/// What a press on an item does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    /// It is ticked now.
    Tick,
    /// Its tick goes.
    Untick,
    /// Another item comes first.
    NotYet,
}

/// What a press on item `index` does where the items are `ticked` or not. In order, only the
/// first open item can be ticked and only the last tick can be taken back.
pub fn press(ticked: &[bool], index: usize, in_order: bool) -> Press {
    let on = |i: usize| ticked.get(i).copied().unwrap_or(false);
    let free = if on(index) {
        !(index + 1..ticked.len()).any(on)
    } else {
        (0..index).all(on)
    };
    match (on(index), free || !in_order) {
        (_, false) => Press::NotYet,
        (true, true) => Press::Untick,
        (false, true) => Press::Tick,
    }
}

/// How many are still open.
pub fn left(ticked: &[bool]) -> usize {
    ticked.iter().filter(|on| !**on).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_order_only_the_next_is_ticked_and_only_the_last_is_taken_back() {
        let now = [true, true, false, false];
        let all = |in_order| [0, 1, 2, 3].map(|i| press(&now, i, in_order));
        use Press::{NotYet, Tick, Untick};
        assert_eq!(all(true), [NotYet, Untick, Tick, NotYet]);
        assert_eq!(all(false), [Untick, Untick, Tick, Tick]);
        assert_eq!(left(&now), 2);
    }

    #[test]
    fn a_hole_is_filled_first_and_nothing_is_past_the_end() {
        let odd = [false, true, false];
        assert_eq!(press(&odd, 0, true), Press::Tick);
        assert_eq!(press(&odd, 1, true), Press::Untick);
        assert_eq!(press(&odd, 2, true), Press::NotYet);
        assert_eq!(press(&[], 0, true), Press::Tick);
        assert_eq!(left(&[]), 0);
    }
}

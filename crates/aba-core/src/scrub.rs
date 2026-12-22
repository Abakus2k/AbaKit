//! What stands along a slider over a time (0.10.0): the named marks over the track with rows for
//! their labels, the selected part, and the rules of the buttons beside it.

use crate::chart::scale::Linear;
use crate::chart::{LiveMark, MarkLine, PLOT_W, place_marks};

/// The height of a row of labels, and of the ticks under them, in px.
const ROW: f64 = 14.0;
const TICK: f64 = 10.0;

/// The marks and the selected part, in the units of a chart's plot (0 to 1000 across).
#[derive(Debug, Clone, PartialEq)]
pub struct ScrubGeom {
    pub height: f64,
    /// Where the labels end and the ticks begin, in px.
    pub base: f64,
    pub marks: Vec<MarkLine>,
    /// The selected part.
    pub band: Option<(f64, f64)>,
}

/// The geometry over a track from second `from` to second `to` that is `width` px wide.
pub fn scrub(
    (from, to): (f64, f64),
    marks: &[LiveMark],
    range: Option<(f64, f64)>,
    width: f64,
) -> ScrubGeom {
    let x = Linear::new((from, to), (0.0, PLOT_W));
    let width = if width.is_finite() && width > 0.0 {
        width
    } else {
        300.0
    };
    let (marks, rows) = place_marks(marks, &x, width);
    let base = rows as f64 * ROW;
    ScrubGeom {
        height: base + TICK,
        base,
        marks,
        band: range
            .filter(|r| r.0.is_finite() && r.1.is_finite() && r.0 <= r.1)
            .map(|r| (x.at(r.0).clamp(0.0, PLOT_W), x.at(r.1).clamp(0.0, PLOT_W))),
    }
}

/// The part that starts at `at`: it keeps its end where that lies later, else it goes to `to`.
pub fn starts_here(range: Option<(f64, f64)>, at: f64, to: f64) -> (f64, f64) {
    match range {
        Some((_, end)) if end > at => (at, end),
        _ => (at, to),
    }
}

/// The part that ends at `at`: it keeps its start where that lies earlier, else it begins at
/// `from`.
pub fn ends_here(range: Option<(f64, f64)>, at: f64, from: f64) -> (f64, f64) {
    match range {
        Some((start, _)) if start < at => (start, at),
        _ => (from, at),
    }
}

/// The second of the mark before (`back`) or after `at`, nearer than half of `step` counting as
/// there; none at the end of the row.
pub fn mark_beside(marks: &[LiveMark], at: f64, step: f64, back: bool) -> Option<f64> {
    let half = step.abs() / 2.0;
    let marks = marks.iter().map(|m| m.x).filter(|x| x.is_finite());
    if back {
        marks.filter(|x| *x < at - half).max_by(f64::total_cmp)
    } else {
        marks.filter(|x| *x > at + half).min_by(f64::total_cmp)
    }
}

/// The name of the mark at `at`, within half of `step`.
pub fn mark_at(marks: &[LiveMark], at: f64, step: f64) -> Option<&str> {
    marks
        .iter()
        .filter(|m| (m.x - at).abs() <= step.abs() / 2.0)
        .min_by(|a, b| (a.x - at).abs().total_cmp(&(b.x - at).abs()))
        .map(|m| m.label.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marks() -> Vec<LiveMark> {
        vec![
            LiveMark::new(10.0, "Start"),
            LiveMark::new(12.0, "Full flow"),
            LiveMark::new(98.0, "End"),
            LiveMark::new(500.0, "Beyond"),
        ]
    }

    #[test]
    fn labels_that_would_meet_take_another_row() {
        let geom = scrub((0.0, 100.0), &marks(), Some((20.0, 50.0)), 300.0);
        assert_eq!(geom.marks.len(), 3, "the one beyond the end is not drawn");
        assert_eq!((geom.base, geom.height), (28.0, 38.0));
        assert_ne!(geom.marks[0].text_y, geom.marks[1].text_y);
        assert!(geom.marks[2].before);
        assert_eq!(geom.band, Some((200.0, 500.0)));
        let bare = scrub((0.0, 100.0), &[], Some((f64::NAN, 1.0)), f64::NAN);
        assert_eq!((bare.height, bare.band), (10.0, None));
        let wide = scrub((0.0, 100.0), &[], Some((-50.0, 900.0)), 300.0);
        assert_eq!(wide.band, Some((0.0, 1000.0)));
    }

    #[test]
    fn a_part_keeps_its_other_end_where_it_can() {
        assert_eq!(starts_here(None, 10.0, 60.0), (10.0, 60.0));
        assert_eq!(starts_here(Some((0.0, 30.0)), 10.0, 60.0), (10.0, 30.0));
        assert_eq!(starts_here(Some((0.0, 30.0)), 40.0, 60.0), (40.0, 60.0));
        assert_eq!(ends_here(None, 10.0, 0.0), (0.0, 10.0));
        assert_eq!(ends_here(Some((5.0, 30.0)), 10.0, 0.0), (5.0, 10.0));
        assert_eq!(ends_here(Some((20.0, 30.0)), 10.0, 0.0), (0.0, 10.0));
    }

    #[test]
    fn the_buttons_go_from_mark_to_mark() {
        let marks = marks();
        assert_eq!(mark_beside(&marks, 11.0, 0.1, false), Some(12.0));
        assert_eq!(mark_beside(&marks, 12.0, 0.1, false), Some(98.0));
        assert_eq!(mark_beside(&marks, 12.0, 0.1, true), Some(10.0));
        assert_eq!(mark_beside(&marks, 10.0, 0.1, true), None);
        assert_eq!(mark_at(&marks, 12.04, 0.1), Some("Full flow"));
        assert_eq!(mark_at(&marks, 13.0, 0.1), None);
    }
}

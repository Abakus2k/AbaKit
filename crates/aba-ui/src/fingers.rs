//! The pointers on a drawing that is moved and zoomed (0.10.0: a map, a chart with a shared
//! cursor): which are down, and how the first two moved since the last event.

pub(crate) type Point = (f64, f64);

/// What a pointer that moved means for the drawing, from the event before to now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Went {
    /// One finger (or the mouse with its button down).
    One(Point, Point),
    /// Two fingers.
    Two([Point; 2], [Point; 2]),
}

/// The first two pointers that are down.
#[derive(Debug, Clone, Default)]
pub(crate) struct Fingers(Vec<(i32, Point)>);

impl Fingers {
    pub(crate) fn down(&mut self, id: i32, at: Point) {
        if self.0.len() < 2 && self.0.iter().all(|(known, _)| *known != id) {
            self.0.push((id, at));
        }
    }

    pub(crate) fn up(&mut self, id: i32) {
        self.0.retain(|(known, _)| *known != id);
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The pointer `id` is at `at` now; nothing for one that is not down.
    pub(crate) fn moved(&mut self, id: i32, at: Point) -> Option<Went> {
        let before: Vec<Point> = self.0.iter().map(|(_, at)| *at).collect();
        self.0.iter_mut().find(|(known, _)| *known == id)?.1 = at;
        match (before.as_slice(), self.0.as_slice()) {
            ([from], [(_, to)]) => Some(Went::One(*from, *to)),
            ([a, b], [(_, c), (_, d)]) => Some(Went::Two([*a, *b], [*c, *d])),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_moves_and_two_pinch_and_a_third_does_not_count() {
        let mut f = Fingers::default();
        assert_eq!(f.moved(1, (5.0, 5.0)), None, "a mouse without its button");
        f.down(1, (0.0, 0.0));
        f.down(1, (9.0, 9.0));
        assert_eq!(
            f.moved(1, (5.0, 5.0)),
            Some(Went::One((0.0, 0.0), (5.0, 5.0)))
        );
        f.down(2, (50.0, 0.0));
        f.down(3, (99.0, 0.0));
        assert_eq!(f.moved(3, (0.0, 0.0)), None);
        assert_eq!(
            f.moved(2, (60.0, 0.0)),
            Some(Went::Two(
                [(5.0, 5.0), (50.0, 0.0)],
                [(5.0, 5.0), (60.0, 0.0)]
            ))
        );
        f.up(1);
        assert_eq!(
            f.moved(2, (61.0, 0.0)),
            Some(Went::One((60.0, 0.0), (61.0, 0.0)))
        );
        f.up(2);
        assert!(f.is_empty());
    }
}

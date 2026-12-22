//! The arithmetic of a picture that is zoomed and moved in a frame (0.10.0, the full screen of
//! `PictureViewer`), without a browser. Lengths are CSS pixels; a point counts from the middle of
//! the frame, where the picture's middle stands at rest.

/// The largest zoom.
pub(crate) const MAX_SCALE: f64 = 6.0;
/// What a double tap zooms to.
pub(crate) const TAP_SCALE: f64 = 2.5;

pub(crate) type Point = (f64, f64);

/// The sizes a zoom is kept in: the frame, and the picture as it fits into it at rest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Frame {
    pub view: Point,
    pub picture: Point,
    /// The largest zoom here ([`MAX_SCALE`] unless an app says less or more).
    pub max: f64,
}

impl Frame {
    /// A picture of the size `natural` that fills `view` as far as its shape allows; one of
    /// unknown size counts as filling it.
    pub(crate) fn fitting(view: Point, natural: Option<Point>) -> Frame {
        let picture = natural
            .filter(|(w, h)| *w > 0.0 && *h > 0.0)
            .map_or(view, |(w, h)| {
                let fit = (view.0 / w).min(view.1 / h);
                (w * fit, h * fit)
            });
        Frame {
            view,
            picture,
            max: MAX_SCALE,
        }
    }

    /// With `max` as the largest zoom; one that is no number or below 1 counts as 1.
    pub(crate) fn most(self, max: f64) -> Frame {
        Frame {
            max: if max.is_finite() { max.max(1.0) } else { 1.0 },
            ..self
        }
    }
}

/// How a picture is shown: `scale` times its size at rest, its middle moved by (`x`, `y`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Zoom {
    pub scale: f64,
    pub x: f64,
    pub y: f64,
}

impl Zoom {
    pub(crate) const REST: Zoom = Zoom {
        scale: 1.0,
        x: 0.0,
        y: 0.0,
    };

    pub(crate) fn is_rest(self) -> bool {
        self.scale <= 1.001
    }

    /// Within the bounds: the scale from 1 to the frame's largest, and no edge of the picture
    /// inside the frame where the picture is larger than it (a side that fits stays in the
    /// middle). Also what a frame that changed its size asks for (a turned phone).
    pub(crate) fn kept(self, frame: Frame) -> Zoom {
        let scale = if self.scale.is_finite() {
            self.scale.clamp(1.0, frame.max)
        } else {
            1.0
        };
        let side = |shift: f64, view: f64, picture: f64| {
            let room = ((picture * scale - view) / 2.0).max(0.0);
            if shift.is_finite() && room.is_finite() {
                shift.clamp(-room, room)
            } else {
                0.0
            }
        };
        Zoom {
            scale,
            x: side(self.x, frame.view.0, frame.picture.0),
            y: side(self.y, frame.view.1, frame.picture.1),
        }
    }

    pub(crate) fn moved(self, dx: f64, dy: f64, frame: Frame) -> Zoom {
        Zoom {
            x: self.x + dx,
            y: self.y + dy,
            ..self
        }
        .kept(frame)
    }

    /// Zoomed to `scale` so that what stands at `from` comes to stand at `to`.
    fn anchored(self, scale: f64, from: Point, to: Point, frame: Frame) -> Zoom {
        let scale = scale.clamp(1.0, frame.max);
        let ratio = scale / self.scale;
        Zoom {
            scale,
            x: to.0 - (from.0 - self.x) * ratio,
            y: to.1 - (from.1 - self.y) * ratio,
        }
        .kept(frame)
    }

    /// `factor` times larger; what stands at `point` stays there.
    pub(crate) fn by(self, factor: f64, point: Point, frame: Frame) -> Zoom {
        self.anchored(self.scale * factor, point, point, frame)
    }

    /// A double tap at `point`: in, or back to rest.
    pub(crate) fn tapped(self, point: Point, frame: Frame) -> Zoom {
        if self.is_rest() {
            self.anchored(TAP_SCALE, point, point, frame)
        } else {
            Zoom::REST
        }
    }

    /// Two fingers that went from `from` to `to`: the picture stays under them.
    pub(crate) fn pinched(self, from: [Point; 2], to: [Point; 2], frame: Frame) -> Zoom {
        let apart = |[a, b]: [Point; 2]| (a.0 - b.0).hypot(a.1 - b.1);
        let between = |[a, b]: [Point; 2]| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        // Two fingers on one spot have no distance to compare with.
        let factor = apart(to) / apart(from).max(1.0);
        self.anchored(self.scale * factor, between(from), between(to), frame)
    }

    /// The CSS `transform` of the picture's frame.
    pub(crate) fn transform(self) -> String {
        format!(
            "translate({:.2}px, {:.2}px) scale({:.4})",
            self.x, self.y, self.scale
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A phone, and a picture as wide as it and 300 px high.
    const FRAME: Frame = Frame {
        view: (400.0, 800.0),
        picture: (400.0, 300.0),
        max: MAX_SCALE,
    };

    fn at(scale: f64, x: f64, y: f64) -> Zoom {
        Zoom { scale, x, y }
    }

    #[test]
    fn a_picture_fills_its_frame_as_far_as_its_shape_allows() {
        assert_eq!(
            Frame::fitting((400.0, 800.0), Some((1600.0, 1200.0))),
            FRAME
        );
        assert_eq!(
            Frame::fitting((400.0, 300.0), Some((10.0, 20.0))).picture,
            (150.0, 300.0)
        );
        assert_eq!(
            Frame::fitting((4.0, 3.0), Some((0.0, 0.0))).picture,
            (4.0, 3.0)
        );
        assert_eq!(Frame::fitting((4.0, 3.0), None).picture, (4.0, 3.0));
    }

    #[test]
    fn what_is_under_a_double_tap_stays_there() {
        let zoomed = Zoom::REST.tapped((100.0, 20.0), FRAME);
        // The picture is 750 px high then, lower than the frame: it stays in the middle there.
        assert_eq!(zoomed, at(2.5, -150.0, 0.0));
        assert_eq!(zoomed.tapped((0.0, 0.0), FRAME), Zoom::REST);
    }

    #[test]
    fn a_picture_is_never_moved_out_of_its_frame() {
        let zoomed = at(2.0, 0.0, 0.0);
        assert_eq!(zoomed.moved(5000.0, 5000.0, FRAME), at(2.0, 200.0, 0.0));
        assert_eq!(zoomed.moved(-50.0, 0.0, FRAME), at(2.0, -50.0, 0.0));
        assert_eq!(Zoom::REST.moved(50.0, 50.0, FRAME), Zoom::REST);
        let high = at(4.0, 0.0, 0.0).moved(0.0, 900.0, FRAME);
        assert_eq!(high, at(4.0, 0.0, 200.0));
    }

    #[test]
    fn a_pinch_zooms_by_the_distance_and_moves_with_the_fingers() {
        let from = [(-50.0, 0.0), (50.0, 0.0)];
        let apart = Zoom::REST.pinched(from, [(-150.0, 0.0), (150.0, 0.0)], FRAME);
        assert_eq!(apart, at(3.0, 0.0, 0.0));
        let moved = Zoom::REST.pinched(from, [(-70.0, 0.0), (130.0, 0.0)], FRAME);
        assert_eq!(moved, at(2.0, 30.0, 0.0));
        // Together again, and further than at rest: at rest.
        assert_eq!(
            apart.pinched(from, [(-5.0, 0.0), (5.0, 0.0)], FRAME),
            Zoom::REST
        );
    }

    #[test]
    fn the_scale_has_bounds_and_odd_numbers_do_not_break_it() {
        assert_eq!(Zoom::REST.by(100.0, (0.0, 0.0), FRAME).scale, MAX_SCALE);
        assert_eq!(at(1.2, 0.0, 0.0).by(0.5, (0.0, 0.0), FRAME), Zoom::REST);
        let same = [(10.0, 10.0), (10.0, 10.0)];
        let odd = Zoom::REST.pinched(same, same, FRAME);
        assert!(odd.scale.is_finite() && odd.x.is_finite());
        let empty = Frame {
            view: (0.0, 0.0),
            picture: (f64::NAN, 0.0),
            max: MAX_SCALE,
        };
        assert_eq!(Zoom::REST.moved(1.0, 1.0, empty), Zoom::REST);
    }

    #[test]
    fn an_app_can_say_how_far_it_zooms() {
        let four = FRAME.most(4.0);
        assert_eq!(Zoom::REST.by(100.0, (0.0, 0.0), four).scale, 4.0);
        assert_eq!(Zoom::REST.tapped((0.0, 0.0), FRAME.most(2.0)).scale, 2.0);
        for odd in [0.0, -3.0, f64::NAN, f64::INFINITY] {
            assert_eq!(Zoom::REST.by(3.0, (0.0, 0.0), FRAME.most(odd)), Zoom::REST);
        }
    }

    #[test]
    fn a_frame_that_turned_keeps_the_picture_in_it() {
        let zoomed = at(3.0, 400.0, 0.0);
        assert_eq!(zoomed.kept(FRAME), zoomed);
        let turned = Frame::fitting((800.0, 400.0), Some((400.0, 300.0)));
        let kept = zoomed.kept(turned);
        assert_eq!(kept.scale, 3.0);
        assert!((kept.x - 400.0).abs() < 1.0 && kept.y == 0.0, "{kept:?}");
        let narrow = Frame::fitting((400.0, 400.0), Some((400.0, 300.0)));
        assert_eq!(zoomed.kept(narrow.most(2.0)), at(2.0, 200.0, 0.0));
    }

    #[test]
    fn the_transform_is_plain_css() {
        assert_eq!(
            at(2.0, -1.5, 0.0).transform(),
            "translate(-1.50px, 0.00px) scale(2.0000)"
        );
    }
}

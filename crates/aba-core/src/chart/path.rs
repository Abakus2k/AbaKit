//! SVG path data: [`line`], [`area`] and [`bar`], every number written by [`coord`], so both
//! twins write the same bytes for the same geometry.

/// A coordinate as the chart markup writes it: rounded to a tenth (half up, as JavaScript's
/// `Math.round`), without a trailing `.0`, never `-0`; a value that is not finite is `0`.
/// `coord(12.34)` is `"12.3"`, `coord(50.0)` is `"50"`, `coord(-0.04)` is `"0"`.
pub fn coord(v: f64) -> String {
    if !v.is_finite() {
        return "0".to_string();
    }
    let scaled = v * 10.0;
    let floor = scaled.floor();
    // half up; the small allowance keeps 0.15 (which is 1.4999.. times ten) from going down
    let rounded = if scaled - floor >= 0.5 - 1e-9 {
        floor + 1.0
    } else {
        floor
    };
    let v = rounded / 10.0;
    if v == 0.0 {
        "0".to_string()
    } else {
        format!("{v}")
    }
}

/// What a line does where a value is missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Gaps {
    /// It goes straight on to the next value (a series that is measured now and then).
    #[default]
    Span,
    /// It stops and starts again at the next value (a series that has no value there).
    Break,
}

/// The path data of a line through `points` (`None` is a missing value): `M x y L x y ...`. A
/// point that stands alone (the only one, or one between two breaks) is a zero-length segment
/// (`M x y h0`), which a round line cap draws as a dot. No point gives an empty string.
pub fn line(points: &[Option<(f64, f64)>], gaps: Gaps) -> String {
    runs(points, gaps)
        .iter()
        .map(|run| {
            let mut d = String::new();
            for (k, (x, y)) in run.iter().enumerate() {
                if k > 0 {
                    d.push(' ');
                }
                d.push(if k == 0 { 'M' } else { 'L' });
                d.push_str(&coord(*x));
                d.push(' ');
                d.push_str(&coord(*y));
            }
            if run.len() == 1 {
                d.push_str(" h0");
            }
            d
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The path data of the area between a line through `points` and the horizontal `baseline`
/// (a y): one closed shape per run of values (`Gaps::Break`) or one for all (`Gaps::Span`). A
/// run of one point has no area.
pub fn area(points: &[Option<(f64, f64)>], baseline: f64, gaps: Gaps) -> String {
    runs(points, gaps)
        .iter()
        .filter(|run| run.len() > 1)
        .map(|run| {
            let (x0, _) = run[0];
            let (xn, _) = run[run.len() - 1];
            let mut d = format!("M{} {}", coord(x0), coord(baseline));
            for (x, y) in run {
                d.push_str(&format!(" L{} {}", coord(*x), coord(*y)));
            }
            d.push_str(&format!(" L{} {} Z", coord(xn), coord(baseline)));
            d
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The runs of points a line draws without lifting the pen.
fn runs(points: &[Option<(f64, f64)>], gaps: Gaps) -> Vec<Vec<(f64, f64)>> {
    let mut out: Vec<Vec<(f64, f64)>> = vec![Vec::new()];
    for point in points {
        match point.filter(|(x, y)| x.is_finite() && y.is_finite()) {
            Some(p) => out.last_mut().expect("one run at least").push(p),
            None if gaps == Gaps::Break && !out.last().expect("one run at least").is_empty() => {
                out.push(Vec::new());
            }
            None => {}
        }
    }
    out.retain(|run| !run.is_empty());
    out
}

/// The side of a bar where its value is: the rounded end. The opposite side (the base, on the
/// zero line) stays square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Top,
    Bottom,
    Left,
    Right,
}

/// The radius of a bar's rounded data end, in view-box units both ways. A plot stretches its x
/// (`preserveAspectRatio="none"`): y is in px, so the corner is 4 px high, but x is a
/// thousandth of the plot's width per unit, so on a plot 230 px wide the corner is under 1 px
/// wide and looks nearly square; only on a plot about 1000 px wide is it round.
pub const BAR_RADIUS: f64 = 4.0;

/// The path data of a bar from `(x, y)`, `w` wide and `h` high, its `end` rounded with
/// [`BAR_RADIUS`] (less on a bar thinner or shorter than twice that), its base square. A width
/// or height below zero is read as zero; a bar without size is an empty string.
pub fn bar(x: f64, y: f64, w: f64, h: f64, end: End) -> String {
    let (w, h) = (w.max(0.0), h.max(0.0));
    if !(x.is_finite() && y.is_finite() && w.is_finite() && h.is_finite()) || w == 0.0 || h == 0.0 {
        return String::new();
    }
    let r = match end {
        End::Top | End::Bottom => BAR_RADIUS.min(w / 2.0).min(h),
        End::Left | End::Right => BAR_RADIUS.min(h / 2.0).min(w),
    };
    let (c, rr) = (coord, coord(r));
    let (x1, y1) = (x + w, y + h);
    match end {
        End::Top => format!(
            "M{} {} V{} A{rr} {rr} 0 0 1 {} {} H{} A{rr} {rr} 0 0 1 {} {} V{} Z",
            c(x),
            c(y1),
            c(y + r),
            c(x + r),
            c(y),
            c(x1 - r),
            c(x1),
            c(y + r),
            c(y1)
        ),
        End::Bottom => format!(
            "M{} {} V{} A{rr} {rr} 0 0 0 {} {} H{} A{rr} {rr} 0 0 0 {} {} V{} Z",
            c(x),
            c(y),
            c(y1 - r),
            c(x + r),
            c(y1),
            c(x1 - r),
            c(x1),
            c(y1 - r),
            c(y)
        ),
        End::Right => format!(
            "M{} {} H{} A{rr} {rr} 0 0 1 {} {} V{} A{rr} {rr} 0 0 1 {} {} H{} Z",
            c(x),
            c(y),
            c(x1 - r),
            c(x1),
            c(y + r),
            c(y1 - r),
            c(x1 - r),
            c(y1),
            c(x)
        ),
        End::Left => format!(
            "M{} {} H{} A{rr} {rr} 0 0 0 {} {} V{} A{rr} {rr} 0 0 0 {} {} H{} Z",
            c(x1),
            c(y),
            c(x + r),
            c(x),
            c(y + r),
            c(y1 - r),
            c(x + r),
            c(y1),
            c(x1)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coord_is_stable() {
        for (v, s) in [
            (0.0, "0"),
            (-0.0, "0"),
            (-0.04, "0"),
            (-0.05, "0"),
            (-0.06, "-0.1"),
            (12.34, "12.3"),
            (12.35, "12.4"),
            (0.15, "0.2"),
            (50.0, "50"),
            (999.96, "1000"),
            (-12.5, "-12.5"),
            (1e7, "10000000"),
            (f64::NAN, "0"),
            (f64::INFINITY, "0"),
            (f64::NEG_INFINITY, "0"),
        ] {
            assert_eq!(coord(v), s, "{v}");
        }
        // the same input always gives the same bytes
        assert_eq!(coord(1.0 / 3.0), coord(1.0 / 3.0));
        assert_eq!(coord(1.0 / 3.0), "0.3");
    }

    fn p(x: f64, y: f64) -> Option<(f64, f64)> {
        Some((x, y))
    }

    #[test]
    fn a_line_spans_or_breaks_at_a_gap() {
        let points = [p(0.0, 10.0), None, p(500.0, 20.5), p(1000.0, 0.0)];
        assert_eq!(line(&points, Gaps::Span), "M0 10 L500 20.5 L1000 0");
        assert_eq!(line(&points, Gaps::Break), "M0 10 h0 M500 20.5 L1000 0");
        assert_eq!(line(&[], Gaps::Span), "");
        assert_eq!(line(&[None, None], Gaps::Break), "");
        assert_eq!(line(&[p(500.0, 4.0)], Gaps::Span), "M500 4 h0");
        // a value that is not finite is a gap, never a NaN in the path
        let nan = [p(0.0, 1.0), p(1.0, f64::NAN), p(2.0, 3.0)];
        assert_eq!(line(&nan, Gaps::Break), "M0 1 h0 M2 3 h0");
        assert!(!line(&nan, Gaps::Span).contains("NaN"));
    }

    #[test]
    fn an_area_closes_on_the_baseline() {
        let points = [
            p(0.0, 10.0),
            p(500.0, 5.0),
            None,
            p(800.0, 6.0),
            p(1000.0, 2.0),
        ];
        assert_eq!(
            area(&points, 20.0, Gaps::Break),
            "M0 20 L0 10 L500 5 L500 20 Z M800 20 L800 6 L1000 2 L1000 20 Z"
        );
        assert_eq!(area(&[p(1.0, 2.0)], 20.0, Gaps::Span), "");
    }

    #[test]
    fn a_bar_rounds_its_data_end_only() {
        assert_eq!(
            bar(10.0, 20.0, 30.0, 80.0, End::Top),
            "M10 100 V24 A4 4 0 0 1 14 20 H36 A4 4 0 0 1 40 24 V100 Z"
        );
        assert_eq!(
            bar(10.0, 100.0, 30.0, 40.0, End::Bottom),
            "M10 100 V136 A4 4 0 0 0 14 140 H36 A4 4 0 0 0 40 136 V100 Z"
        );
        assert_eq!(
            bar(500.0, 5.0, 200.0, 10.0, End::Right),
            "M500 5 H696 A4 4 0 0 1 700 9 V11 A4 4 0 0 1 696 15 H500 Z"
        );
        assert_eq!(
            bar(300.0, 5.0, 200.0, 10.0, End::Left),
            "M500 5 H304 A4 4 0 0 0 300 9 V11 A4 4 0 0 0 304 15 H500 Z"
        );
        // a thin bar gets a smaller radius, a bar without size nothing
        assert!(bar(0.0, 0.0, 3.0, 50.0, End::Top).contains("A1.5 1.5"));
        assert_eq!(bar(0.0, 0.0, 0.0, 50.0, End::Top), "");
        assert_eq!(bar(0.0, 0.0, 10.0, -5.0, End::Top), "");
        assert_eq!(bar(f64::NAN, 0.0, 10.0, 5.0, End::Top), "");
    }
}

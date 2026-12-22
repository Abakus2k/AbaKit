//! One cursor and one zoom for several charts over the same seconds (0.10.0): [`ChartCursor`],
//! which a page makes once and hands to each `LiveChart`, and [`ChartZoomBar`], its buttons.

use aba_core::chart::{moved_range, time_text, zoomed_range};
use aba_core::fill;
use leptos::prelude::*;

use crate::icon::Icon;
use crate::lang::{lang, texts};
use crate::widgets::common::{class_attr, tool_button};

/// What the charts of a page share. `Copy`: make it once and pass it to each chart.
///
/// ```ignore
/// let cursor = ChartCursor::new();
/// view! {
///     <ChartZoomBar cursor />
///     <LiveChart title="Altitude" unit="m" series=vec![..] cursor />
///     <LiveChart title="Speed" unit="m/s" series=vec![..] cursor />
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ChartCursor {
    /// The second whose values the charts read out; none while nobody points at one.
    pub at: RwSignal<Option<f64>>,
    /// The seconds the charts show; each chart's own window while it is none.
    pub range: RwSignal<Option<(f64, f64)>>,
    /// From the first to the last second any of the charts has now.
    whole: RwSignal<Option<(f64, f64)>>,
    /// The seconds of each chart that has some, by its number.
    charts: StoredValue<Vec<(u32, (f64, f64))>>,
    /// The number of the next chart.
    next: StoredValue<u32>,
}

impl Default for ChartCursor {
    fn default() -> Self {
        ChartCursor::new()
    }
}

impl ChartCursor {
    pub fn new() -> ChartCursor {
        ChartCursor {
            at: RwSignal::new(None),
            range: RwSignal::new(None),
            whole: RwSignal::new(None),
            charts: StoredValue::new(Vec::new()),
            next: StoredValue::new(0),
        }
    }

    /// A number for a chart that takes part.
    pub(crate) fn join(self) -> u32 {
        self.next
            .try_update_value(|n| {
                *n += 1;
                *n
            })
            .unwrap_or_default()
    }

    /// The chart `chart` tells the seconds it has now; none when it has no point or is gone. A zoom
    /// into seconds that no chart has any more (a new run began at 0) ends.
    pub(crate) fn note(self, chart: u32, has: Option<(f64, f64)>) {
        let now = self.charts.try_update_value(|all| {
            all.retain(|(other, _)| *other != chart);
            all.extend(has.map(|has| (chart, has)));
            all.iter()
                .map(|(_, has)| *has)
                .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
        });
        let (Some(now), Some(before)) = (now, self.whole.try_get_untracked()) else {
            return;
        };
        if before == now {
            return;
        }
        self.whole.set(now);
        if let (Some(whole), Some(Some(range))) = (now, self.range.try_get_untracked())
            && (range.1 <= whole.0 || range.0 >= whole.1)
        {
            self.range.set(None);
        }
    }

    /// The seconds shown, for the bar: all of them without a zoom.
    fn shown(self) -> Option<(f64, f64)> {
        self.range.get().or_else(|| self.whole.get())
    }

    /// `factor` times larger around the second `around`, in a chart that shows `shown` now.
    pub(crate) fn zoom_from(self, shown: (f64, f64), factor: f64, around: f64) {
        if let Some(whole) = self.whole.get_untracked() {
            self.range.set(zoomed_range(shown, whole, factor, around));
        }
    }

    /// `factor` times larger around the cursor, or around the middle without one.
    pub fn zoom(self, factor: f64) {
        let (range, whole) = (self.range.get_untracked(), self.whole.get_untracked());
        let Some(shown) = range.or(whole) else {
            return;
        };
        let at = self.at.get_untracked();
        let around = at
            .filter(|at| (shown.0..=shown.1).contains(at))
            .unwrap_or((shown.0 + shown.1) / 2.0);
        self.zoom_from(shown, factor, around);
    }

    /// The shown seconds moved by `part` of their length, later for a positive one.
    pub fn move_by(self, part: f64) {
        if let (Some(range), Some(whole)) = (self.range.get_untracked(), self.whole.get_untracked())
        {
            let by = part * (range.1 - range.0);
            self.range.set(Some(moved_range(range, whole, by)));
        }
    }

    /// No zoom.
    pub fn show_all(self) {
        self.range.set(None);
    }
}

/// The buttons for the zoom that charts with one [`ChartCursor`] share, and the seconds shown.
#[component]
pub fn ChartZoomBar(
    cursor: ChartCursor,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let shown = Memo::new(move |_| cursor.shown());
    let ends = Memo::new(move |_| {
        let (range, whole) = (cursor.range.get()?, cursor.whole.get()?);
        Some((range.0 <= whole.0, range.1 >= whole.1))
    });
    let all = move || cursor.range.get().is_none();
    view! {
        <div
            class=class_attr("chart-zoom", class)
            role="group"
            aria-label=move || texts().tools.time_shown
        >
            {tool_button(
                Icon::ChevronLeft,
                || texts().tools.earlier,
                move || ends.get().is_none_or(|e| e.0),
                move || cursor.move_by(-0.5),
            )}
            {tool_button(Icon::Minus, || texts().live.zoom_out, all, move || cursor.zoom(0.5))}
            {tool_button(Icon::Plus, || texts().live.zoom_in, || false, move || cursor.zoom(2.0))}
            {tool_button(
                Icon::ChevronRight,
                || texts().tools.later,
                move || ends.get().is_none_or(|e| e.1),
                move || cursor.move_by(0.5),
            )}
            {tool_button(Icon::Maximize, || texts().live.show_all, all, move || cursor.show_all())}
            <span class="chart-zoom-range">
                {move || {
                    let lang = lang();
                    shown
                        .get()
                        .map(|(from, to)| {
                            let digits = u8::from(to - from < 20.0);
                            fill(
                                texts().tools.from_to,
                                &[
                                    ("first", &time_text(lang, from, digits)),
                                    ("last", &time_text(lang, to, digits)),
                                ],
                            )
                        })
                }}
            </span>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_charts_share_what_they_have_and_one_zoom() {
        let owner = Owner::new();
        owner.with(|| {
            let cursor = ChartCursor::new();
            cursor.zoom(2.0);
            assert_eq!(cursor.range.get_untracked(), None, "no chart yet");
            let (one, two) = (cursor.join(), cursor.join());
            cursor.note(one, Some((0.0, 100.0)));
            cursor.note(two, Some((10.0, 200.0)));
            cursor.zoom(2.0);
            assert_eq!(cursor.range.get_untracked(), Some((50.0, 150.0)));
            cursor.at.set(Some(50.0));
            cursor.zoom(2.0);
            assert_eq!(cursor.range.get_untracked(), Some((50.0, 100.0)));
            cursor.move_by(0.5);
            assert_eq!(cursor.range.get_untracked(), Some((75.0, 125.0)));
            cursor.move_by(99.0);
            assert_eq!(cursor.range.get_untracked(), Some((150.0, 200.0)));
            cursor.zoom(0.001);
            assert_eq!(cursor.range.get_untracked(), None);
        });
    }

    #[test]
    fn what_no_chart_has_any_more_is_not_shown() {
        let owner = Owner::new();
        owner.with(|| {
            let cursor = ChartCursor::new();
            let (one, two) = (cursor.join(), cursor.join());
            cursor.note(one, Some((0.0, 100.0)));
            cursor.note(two, Some((0.0, 300.0)));
            // Old points go in front, and a chart leaves the page.
            cursor.note(one, Some((50.0, 150.0)));
            assert_eq!(cursor.whole.get_untracked(), Some((0.0, 300.0)));
            cursor.note(two, None);
            assert_eq!(cursor.whole.get_untracked(), Some((50.0, 150.0)));
            // A zoom that still shows something stays; a new run ends the one that does not.
            cursor.range.set(Some((100.0, 140.0)));
            cursor.note(one, Some((60.0, 160.0)));
            assert_eq!(cursor.range.get_untracked(), Some((100.0, 140.0)));
            cursor.note(one, Some((0.0, 2.0)));
            assert_eq!(cursor.range.get_untracked(), None);
            cursor.note(one, None);
            assert_eq!(cursor.whole.get_untracked(), None);
        });
    }
}

//! One cursor and one zoom for several charts over the same seconds (0.10.0): [`ChartCursor`],
//! which a page makes once and hands to each `LiveChart`, and [`ChartZoomBar`], its buttons.

use aba_core::chart::{moved_range, time_text, zoomed_range};
use aba_core::fill;
use leptos::prelude::*;

use crate::icon::{Icon, icon as draw};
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
    /// Whether a zoomed part keeps its length and stays at the newest second while points come
    /// (0.11.0). Moving to an earlier part, or "show everything", switches it off.
    pub follow: RwSignal<bool>,
    /// Whether a mouse over a plot put `at` there: it goes when the mouse leaves.
    pub(crate) hovered: RwSignal<bool>,
    /// From the first to the last second any of the charts has now.
    whole: RwSignal<Option<(f64, f64)>>,
    /// From the first to the last second the charts show without a zoom: their windows.
    view: RwSignal<Option<(f64, f64)>>,
    /// Each chart that has some points, by its number.
    charts: StoredValue<Vec<(u32, Has)>>,
    /// The number of the next chart.
    next: StoredValue<u32>,
}

/// What a chart has: from its first to its last second, and its window.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Has {
    pub(crate) whole: (f64, f64),
    pub(crate) window: Option<f64>,
}

impl Has {
    /// The part of it that the chart shows without a zoom.
    fn view(self) -> (f64, f64) {
        let (from, to) = self.whole;
        let window = self.window.filter(|w| w.is_finite() && *w > 0.0);
        (window.map_or(from, |w| (to - w).max(from)), to)
    }
}

fn union(spans: impl Iterator<Item = (f64, f64)>) -> Option<(f64, f64)> {
    spans.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
}

/// Whether `range` reaches the second `end`, give or take a fiftieth of its length.
fn reaches(range: (f64, f64), end: f64) -> bool {
    range.1 >= end - (range.1 - range.0) * 0.02
}

/// "0:00 to 5:00": the seconds shown, as the bar writes them and a screen reader is told.
pub(crate) fn range_text((from, to): (f64, f64)) -> String {
    let lang = lang();
    let digits = u8::from(to - from < 20.0);
    fill(
        texts().tools.from_to,
        &[
            ("first", &time_text(lang, from, digits)),
            ("last", &time_text(lang, to, digits)),
        ],
    )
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
            follow: RwSignal::new(false),
            hovered: RwSignal::new(false),
            whole: RwSignal::new(None),
            view: RwSignal::new(None),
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

    /// The chart `chart` tells what it has now; none when it has no point or is gone. A zoom
    /// into seconds that no chart has any more (a new run began at 0) ends; one that follows
    /// the newest second moves with it.
    pub(crate) fn note(self, chart: u32, has: Option<Has>) {
        let now = self.charts.try_update_value(|all| {
            all.retain(|(other, _)| *other != chart);
            all.extend(has.map(|has| (chart, has)));
            (
                union(all.iter().map(|(_, has)| has.whole)),
                union(all.iter().map(|(_, has)| has.view())),
            )
        });
        let (Some((now, view)), Some(before), Some(seen)) = (
            now,
            self.whole.try_get_untracked(),
            self.view.try_get_untracked(),
        ) else {
            return;
        };
        if seen != view {
            self.view.set(view);
        }
        if before == now {
            return;
        }
        self.whole.set(now);
        let (Some(whole), Some(Some(range))) = (now, self.range.try_get_untracked()) else {
            return;
        };
        if self.follow.try_get_untracked() == Some(true) {
            self.to_newest(range, whole);
        } else if range.1 <= whole.0 || range.0 >= whole.1 {
            self.range.set(None);
        }
    }

    /// The zoomed `range` moved, at its length, to the newest second.
    fn to_newest(self, range: (f64, f64), whole: (f64, f64)) {
        let long = range.1 - range.0;
        let from = (whole.1 - long).max(whole.0);
        if (from, from + long) != range {
            self.range.set(Some((from, from + long)));
        }
    }

    /// Follows the newest second or stays where it is.
    pub fn follow_newest(self, on: bool) {
        self.follow.set(on);
        if let (true, Some(range), Some(whole)) =
            (on, self.range.get_untracked(), self.whole.get_untracked())
        {
            self.to_newest(range, whole);
        }
    }

    /// A part that does not reach the newest second ends the following of it.
    fn check_follow(self, range: Option<(f64, f64)>) {
        let at_end = match (range, self.whole.get_untracked()) {
            (Some(range), Some(whole)) => reaches(range, whole.1),
            _ => false,
        };
        if !at_end && self.follow.get_untracked() {
            self.follow.set(false);
        }
    }

    /// The seconds shown, for the bar: what the charts show without a zoom.
    fn shown(self) -> Option<(f64, f64)> {
        (self.range.get())
            .or_else(|| self.view.get())
            .or_else(|| self.whole.get())
    }

    /// `factor` times larger around the second `around`, in a chart that shows `shown` now.
    pub(crate) fn zoom_from(self, shown: (f64, f64), factor: f64, around: f64) {
        let Some(whole) = self.whole.get_untracked() else {
            return;
        };
        // A window that is not full yet reaches past the points: they are what is zoomed.
        let inside = (shown.0.max(whole.0), shown.1.min(whole.1));
        let shown = if inside.0 < inside.1 { inside } else { shown };
        let range = zoomed_range(shown, whole, factor, around).or_else(|| {
            // Out from charts that show their window alone: there is more than that.
            let windowed = self.view.get_untracked().is_some_and(|v| v.0 > whole.0);
            (factor < 1.0 && windowed).then_some(whole)
        });
        self.check_follow(range);
        self.range.set(range);
    }

    /// `factor` times larger: around the cursor, else around the newest second where that is
    /// shown (it stays in view), else around the middle.
    pub fn zoom(self, factor: f64) {
        let (range, view) = (self.range.get_untracked(), self.view.get_untracked());
        let whole = self.whole.get_untracked();
        let (Some(shown), Some(whole)) = (range.or(view).or(whole), whole) else {
            return;
        };
        let follows = self.follow.get_untracked();
        let around = match self.at.get_untracked() {
            Some(at) if !follows && (shown.0..=shown.1).contains(&at) => at,
            _ if reaches(shown, whole.1) => shown.1,
            _ => (shown.0 + shown.1) / 2.0,
        };
        self.zoom_from(shown, factor, around);
    }

    /// The shown seconds moved by `part` of their length, later for a positive one.
    pub fn move_by(self, part: f64) {
        if let (Some(range), Some(whole)) = (self.range.get_untracked(), self.whole.get_untracked())
        {
            let by = part * (range.1 - range.0);
            let range = Some(moved_range(range, whole, by));
            self.check_follow(range);
            self.range.set(range);
        }
    }

    /// No zoom.
    pub fn show_all(self) {
        self.check_follow(None);
        self.range.set(None);
    }
}

/// The buttons for the zoom that charts with one [`ChartCursor`] share, and the seconds shown.
#[component]
pub fn ChartZoomBar(
    cursor: ChartCursor,
    /// A sixth button, "stay at the newest" (0.11.0): a zoomed part keeps its length and moves
    /// on with the values ([`ChartCursor::follow`]).
    #[prop(optional)]
    follow: bool,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let shown = Memo::new(move |_| cursor.shown());
    // Whether the part shown begins at the first second, and whether it ends at the last.
    let ends = Memo::new(move |_| {
        let (shown, whole) = (cursor.shown()?, cursor.whole.get()?);
        Some((shown.0 <= whole.0, shown.1 >= whole.1))
    });
    let all = move || cursor.range.get().is_none();
    let nothing_more = move || ends.get().is_none_or(|e| e.0 && e.1);
    // What a press changed, for a screen reader.
    let said = RwSignal::new(String::new());
    let say = move || said.set(cursor.shown().map(range_text).unwrap_or_default());
    let press = move |act: fn(ChartCursor)| {
        move || {
            act(cursor);
            untrack(say);
        }
    };
    let live = follow.then(|| {
        view! {
            <button
                class="icon-btn"
                type="button"
                aria-label=move || texts().tools.follow_newest
                title=move || texts().tools.follow_newest
                aria-pressed=move || cursor.follow.get().to_string()
                aria-disabled=move || all().then_some("true")
                on:click=move |_| {
                    if !untrack(all) {
                        cursor.follow_newest(!cursor.follow.get_untracked());
                        untrack(say);
                    }
                }
            >
                {draw(Icon::ChevronsRight)}
            </button>
        }
    });
    view! {
        <div
            class=class_attr("chart-zoom", class)
            role="group"
            aria-label=move || texts().tools.time_shown
        >
            {tool_button(
                Icon::ChevronLeft,
                || texts().tools.earlier,
                move || all() || ends.get().is_none_or(|e| e.0),
                press(|c| c.move_by(-0.5)),
            )}
            {tool_button(
                Icon::Minus,
                || texts().live.zoom_out,
                nothing_more,
                press(|c| c.zoom(0.5)),
            )}
            {tool_button(Icon::Plus, || texts().live.zoom_in, || false, press(|c| c.zoom(2.0)))}
            {tool_button(
                Icon::ChevronRight,
                || texts().tools.later,
                move || all() || ends.get().is_none_or(|e| e.1),
                press(|c| c.move_by(0.5)),
            )}
            {tool_button(
                Icon::Maximize,
                || texts().live.show_all,
                all,
                press(ChartCursor::show_all),
            )}
            {live}
            <span class="chart-zoom-range">{move || shown.get().map(range_text)}</span>
            <span class="sr-only" role="status">
                {move || said.get()}
            </span>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has(from: f64, to: f64) -> Option<Has> {
        Some(Has {
            whole: (from, to),
            window: None,
        })
    }

    fn windowed(from: f64, to: f64, window: f64) -> Option<Has> {
        Some(Has {
            whole: (from, to),
            window: Some(window),
        })
    }

    #[test]
    fn the_charts_share_what_they_have_and_one_zoom() {
        let owner = Owner::new();
        owner.with(|| {
            let cursor = ChartCursor::new();
            cursor.zoom(2.0);
            assert_eq!(cursor.range.get_untracked(), None, "no chart yet");
            let (one, two) = (cursor.join(), cursor.join());
            cursor.note(one, has(0.0, 100.0));
            cursor.note(two, has(10.0, 200.0));
            // The newest second stays in view.
            cursor.zoom(2.0);
            assert_eq!(cursor.range.get_untracked(), Some((100.0, 200.0)));
            // Around the cursor, once somebody points.
            cursor.at.set(Some(150.0));
            cursor.zoom(2.0);
            assert_eq!(cursor.range.get_untracked(), Some((125.0, 175.0)));
            // Away from the newest second the middle is kept.
            cursor.at.set(None);
            cursor.zoom(2.0);
            assert_eq!(cursor.range.get_untracked(), Some((137.5, 162.5)));
            cursor.range.set(Some((50.0, 100.0)));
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
            cursor.note(one, has(0.0, 100.0));
            cursor.note(two, has(0.0, 300.0));
            // Old points go in front, and a chart leaves the page.
            cursor.note(one, has(50.0, 150.0));
            assert_eq!(cursor.whole.get_untracked(), Some((0.0, 300.0)));
            cursor.note(two, None);
            assert_eq!(cursor.whole.get_untracked(), Some((50.0, 150.0)));
            // A zoom that still shows something stays; a new run ends the one that does not.
            cursor.range.set(Some((100.0, 140.0)));
            cursor.note(one, has(60.0, 160.0));
            assert_eq!(cursor.range.get_untracked(), Some((100.0, 140.0)));
            cursor.note(one, has(0.0, 2.0));
            assert_eq!(cursor.range.get_untracked(), None);
            cursor.note(one, None);
            assert_eq!(cursor.whole.get_untracked(), None);
        });
    }

    #[test]
    fn a_zoom_starts_from_the_windows_and_follows_when_asked() {
        let owner = Owner::new();
        owner.with(|| {
            let cursor = ChartCursor::new();
            let (one, two) = (cursor.join(), cursor.join());
            cursor.note(one, windowed(0.0, 600.0, 60.0));
            cursor.note(two, windowed(0.0, 600.0, 30.0));
            assert_eq!(cursor.shown(), Some((540.0, 600.0)));
            cursor.zoom(2.0);
            assert_eq!(cursor.range.get_untracked(), Some((570.0, 600.0)));
            cursor.show_all();
            cursor.zoom(0.5);
            assert_eq!(cursor.range.get_untracked(), Some((480.0, 600.0)));
            // It stays where it is while points come, until it is told to follow.
            cursor.note(one, windowed(0.0, 610.0, 60.0));
            assert_eq!(cursor.range.get_untracked(), Some((480.0, 600.0)));
            cursor.follow_newest(true);
            assert_eq!(cursor.range.get_untracked(), Some((490.0, 610.0)));
            cursor.note(one, windowed(0.0, 620.0, 60.0));
            assert_eq!(cursor.range.get_untracked(), Some((500.0, 620.0)));
            cursor.at.set(Some(550.0));
            cursor.zoom(2.0);
            assert_eq!(cursor.range.get_untracked(), Some((560.0, 620.0)));
            assert!(cursor.follow.get_untracked());
            cursor.move_by(-0.5);
            assert!(!cursor.follow.get_untracked(), "an earlier part is kept");
            assert_eq!(cursor.range.get_untracked(), Some((530.0, 590.0)));
            // All the way out: the whole, which charts with a window do not show by themselves.
            cursor.zoom(0.001);
            assert_eq!(cursor.range.get_untracked(), Some((0.0, 620.0)));
            cursor.zoom(0.5);
            assert_eq!(cursor.range.get_untracked(), Some((0.0, 620.0)));
            cursor.show_all();
            assert_eq!(cursor.range.get_untracked(), None);
        });
    }

    #[test]
    fn a_window_that_is_not_full_yet_is_zoomed_over_its_points() {
        let owner = Owner::new();
        owner.with(|| {
            let cursor = ChartCursor::new();
            let one = cursor.join();
            cursor.note(one, windowed(0.0, 10.0, 60.0));
            assert_eq!(cursor.shown(), Some((0.0, 10.0)));
            // A chart hands over its axis, which is a whole window long.
            cursor.zoom_from((0.0, 60.0), 2.0, 10.0);
            assert_eq!(cursor.range.get_untracked(), Some((5.0, 10.0)));
        });
    }
}

//! A chart that grows while it is shown (0.10.0): [`LiveChart`] draws up to a few series over seconds
//! with the geometry of [`aba_core::chart::live()`], the same markup the maud twin writes.
//!
//! The app appends to a signal of points as often as it likes; the chart looks at it five times a
//! second at most, reads the points where they are (nothing is copied) and writes one path per
//! series. A quarter of an hour at ten points a second costs about as much per drawing as a
//! minute does.

use leptos::html;
use leptos::prelude::*;

use aba_core::chart::{
    Dash, LiveGeom, LiveLine, LiveSpec, Size, Slot, coord, live, live_cursor, moved_range,
};
pub use aba_core::chart::{LiveLimit, LiveMark};

use super::cursor::ChartCursor;
use super::line::view_x;
use super::{Swatch, chart_id, class_of, pct, slot_class, slot_dash_class, swatch};
use crate::fingers::{Fingers, Went};
use crate::icon::Icon;
use crate::lang::{lang, texts};
use crate::util::{on_size, throttled};
use crate::widgets::button::IconButton;

/// The least time between two drawings.
const DRAW_MS: f64 = 200.0;
/// The least time between two changes of what a screen reader finds.
const SAY_MS: f64 = 2000.0;

/// One series of a [`LiveChart`]: its name, its points, its colour and its dash.
#[derive(Clone)]
pub struct LiveSeries {
    label: Signal<String>,
    points: Signal<Vec<(f64, f64)>>,
    slot: Option<Slot>,
    dash: Dash,
}

impl LiveSeries {
    /// `points` are `(seconds, value)`, the seconds ascending; the app appends to them (and may
    /// drop old ones in front). A value that is not finite is a hole.
    pub fn new(
        label: impl Into<Signal<String>>,
        points: impl Into<Signal<Vec<(f64, f64)>>>,
    ) -> LiveSeries {
        LiveSeries {
            label: label.into(),
            points: points.into(),
            slot: None,
            dash: Dash::Solid,
        }
    }

    /// The colour; the first free one in order without it.
    pub fn slot(mut self, slot: Slot) -> LiveSeries {
        self.slot = Some(slot);
        self
    }

    /// Drawn with `dash`: dashed for an estimate.
    pub fn dash(mut self, dash: Dash) -> LiveSeries {
        self.dash = dash;
        self
    }
}

/// A chart of values over seconds that grows while it is shown.
///
/// ```ignore
/// let altitude = RwSignal::new(Vec::new()); // altitude.update(|p| p.push((seconds, metres)))
/// view! {
///     <LiveChart
///         title="Altitude"
///         unit="m"
///         series=vec![
///             LiveSeries::new("Measured", altitude),
///             LiveSeries::new("Estimate", estimate).dash(Dash::Dashed),
///         ]
///         window=60.0
///         limits=vec![LiveLimit::new(120.0, "Limit")]
///     />
/// }
/// ```
#[component]
pub fn LiveChart(
    /// The chart's title, its accessible name.
    #[prop(into)]
    title: Signal<String>,
    /// One to three series (more are drawn, but hard to tell apart).
    series: Vec<LiveSeries>,
    /// Written after the last values and in the summary.
    #[prop(optional, into)]
    unit: MaybeProp<String>,
    /// The decimals of the last values.
    #[prop(default = 1)]
    digits: u8,
    /// Shows the last so many seconds; everything without it.
    #[prop(optional, into)]
    window: MaybeProp<f64>,
    /// The second it is now, where the axis goes on while no point comes.
    #[prop(optional, into)]
    now: MaybeProp<f64>,
    /// Two points farther apart than this many seconds are not joined.
    #[prop(default = 2.0)]
    gap: f64,
    /// Vertical lines at a second, with a short label.
    #[prop(optional, into)]
    marks: Signal<Vec<LiveMark>>,
    /// Horizontal lines to compare with, with a label.
    #[prop(optional, into)]
    limits: Signal<Vec<LiveLimit>>,
    /// The height of the plot in px.
    #[prop(default = 200.0)]
    height: f64,
    /// Whether it stands still; the chart's own signal without it.
    #[prop(optional)]
    paused: Option<RwSignal<bool>>,
    /// The button that stops it and lets it go on. Leave it out only where the page has another
    /// way to stop what moves.
    #[prop(default = true)]
    pause_button: bool,
    /// The cursor and the zoom it shares with other charts of the page: pointing at a second
    /// reads every chart's values there.
    #[prop(optional)]
    cursor: Option<ChartCursor>,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = chart_id(id);
    let (title_id, sum_id) = (format!("{id}-title"), format!("{id}-sum"));
    let paused = paused.unwrap_or_else(|| RwSignal::new(false));
    let width = RwSignal::new(Size::default().width);
    let plot = NodeRef::<html::Div>::new();
    on_size(plot, move |_, _| {
        // The plot's own px, which a page that is shown larger (CSS `zoom`) does not change.
        let w = plot
            .get_untracked()
            .map_or(0.0, |el| f64::from(el.client_width()));
        if w > 0.0 && (w - width.get_untracked()).abs() >= 1.0 {
            width.set(w);
        }
    });

    let looks: Vec<(Slot, Dash)> = series
        .iter()
        .enumerate()
        .map(|(k, s)| (s.slot.unwrap_or_else(|| Slot::nth(k)), s.dash))
        .collect();
    let series = StoredValue::new(series);
    let looks = StoredValue::new(looks);
    let turn = throttled(DRAW_MS, move || {
        series.with_value(|all| all.iter().for_each(|s| s.points.track()));
        now.track();
    });
    // Where the picture stood when it was stopped: later points wait.
    let held = Memo::new(move |_| {
        paused.get().then(|| {
            series.with_value(|all| {
                let last = |s: &LiveSeries| {
                    s.points
                        .with_untracked(|p| p.last().map_or(f64::NEG_INFINITY, |p| p.0))
                };
                let end = all.iter().map(last).fold(f64::NEG_INFINITY, f64::max);
                (end, now.get_untracked())
            })
        })
    });
    // The series as the geometry takes them: none of their points is copied.
    let with_lines = move |held: Option<(f64, Option<f64>)>, f: &mut dyn FnMut(&[LiveLine<'_>])| {
        series.with_value(|all| {
            let labels: Vec<String> = all.iter().map(|s| s.label.get()).collect();
            let points: Vec<_> = all.iter().map(|s| s.points.read_untracked()).collect();
            let looks = looks.get_value();
            let lines: Vec<LiveLine<'_>> = labels
                .iter()
                .zip(&points)
                .zip(&looks)
                .map(|((label, points), (slot, dash))| {
                    let points: &[(f64, f64)] = points;
                    let to = held.map_or(points.len(), |(end, _)| {
                        points.partition_point(|p| p.0 <= end)
                    });
                    LiveLine {
                        label,
                        slot: *slot,
                        dash: *dash,
                        points: &points[..to],
                    }
                })
                .collect();
            f(&lines);
        });
    };
    let geom = Memo::new(move |before: Option<&LiveGeom>| {
        let held = held.get();
        if held.is_none() {
            turn.track();
        }
        let spec = LiveSpec {
            range: cursor.and_then(|c| c.range.get()),
            lang: lang(),
            unit: unit.get().unwrap_or_default(),
            digits,
            window: window.get(),
            now: held.map_or_else(|| now.get_untracked(), |held| held.1),
            gap,
            marks: marks.get(),
            limits: limits.get(),
            size: Size::new(width.get(), height),
            ends_width: before.map_or(0.0, |g| g.ends_width),
        };
        let mut drawn = None;
        with_lines(held, &mut |lines| drawn = Some(live(&spec, lines)));
        drawn.unwrap_or_else(|| live(&spec, &[]))
    });

    // ---- the shared cursor ----
    if let Some(cursor) = cursor {
        let chart = cursor.join();
        Effect::new(move |_| {
            cursor.note(chart, geom.with(|g| (!g.empty).then_some(g.whole)));
        });
        on_cleanup(move || cursor.note(chart, None));
    }
    // The values at the cursor; at the newest second shown while nobody points at one.
    let values = Memo::new(move |_| {
        let cursor = cursor?;
        let at = cursor.at.get();
        let spec = LiveSpec {
            unit: unit.get().unwrap_or_default(),
            digits,
            gap,
            ..LiveSpec::new(lang())
        };
        geom.with(|g| {
            let read = |at: f64| {
                let mut read = None;
                with_lines(held.get(), &mut |lines| {
                    read = live_cursor(&spec, g, lines, at);
                });
                read
            };
            match at.and_then(read) {
                Some(read) => Some((true, read)),
                None => read(g.shown.1.min(g.whole.1).max(g.shown.0)).map(|read| (false, read)),
            }
        })
    });
    let said = RwSignal::new(String::new());
    let say_values = move || {
        said.set(values.with_untracked(|v| {
            v.as_ref()
                .filter(|(on, _)| *on)
                .map(|(_, read)| read.text())
                .unwrap_or_default()
        }));
    };
    let fingers = StoredValue::new(Fingers::default());
    // The second under a point of the window.
    let second = move |x: f64| {
        let area = plot.get_untracked()?.get_bounding_client_rect();
        let part = view_x(x, area.left(), area.width()) / 1000.0;
        geom.with_untracked(|g| (!g.empty).then_some(g.shown.0 + part * (g.shown.1 - g.shown.0)))
    };
    let place = |ev: &web_sys::PointerEvent| (f64::from(ev.client_x()), f64::from(ev.client_y()));
    let pointed = move |ev: web_sys::PointerEvent, down: bool| {
        let Some(cursor) = cursor else {
            return;
        };
        let at = place(&ev);
        if down {
            fingers.update_value(|f| f.down(ev.pointer_id(), at));
        }
        let went = fingers.try_update_value(|f| f.moved(ev.pointer_id(), at));
        if let Some(Went::Two(from, to)) = went.flatten() {
            let apart = |[a, b]: [(f64, f64); 2]| (a.0 - b.0).abs().max(10.0);
            let (was, is) = ((from[0].0 + from[1].0) / 2.0, (to[0].0 + to[1].0) / 2.0);
            let shown = geom.with_untracked(|g| g.shown);
            if let (Some(before), Some(now)) = (second(was), second(is)) {
                let whole = geom.with_untracked(|g| g.whole);
                let shown = moved_range(shown, whole, before - now);
                cursor.zoom_from(shown, apart(to) / apart(from), before);
            }
        } else if let Some(at) = second(at.0) {
            cursor.at.set(Some(at));
        }
    };
    let lifted = move |ev: web_sys::PointerEvent| {
        fingers.update_value(|f| f.up(ev.pointer_id()));
    };
    let left = move |ev: web_sys::PointerEvent| {
        fingers.update_value(|f| f.up(ev.pointer_id()));
        // A finger that lifts leaves the values it read.
        if let Some(cursor) = cursor.filter(|_| ev.pointer_type() == "mouse") {
            cursor.at.set(None);
        }
    };
    let wheel = move |ev: web_sys::WheelEvent| {
        if let Some(cursor) = cursor.filter(|_| ev.ctrl_key())
            && let Some(at) = second(f64::from(ev.client_x()))
        {
            ev.prevent_default();
            let factor = (-ev.delta_y() * 0.004).clamp(-0.7, 0.7).exp();
            cursor.zoom_from(geom.with_untracked(|g| g.shown), factor, at);
        }
    };
    let key = move |ev: web_sys::KeyboardEvent| {
        let Some(cursor) = cursor else {
            return;
        };
        let on_figure = ev.target() == ev.current_target();
        if !on_figure || ev.ctrl_key() || ev.alt_key() || ev.meta_key() {
            return;
        }
        let (from, to) = geom.with_untracked(|g| (g.shown.0, g.shown.1.min(g.whole.1)));
        let step = (to - from) / if ev.shift_key() { 10.0 } else { 100.0 };
        let now = cursor
            .at
            .get_untracked()
            .filter(|at| (from..=to).contains(at));
        let go = |at: f64| {
            cursor.at.set(Some(at.clamp(from, to)));
            say_values();
        };
        match ev.key().as_str() {
            "ArrowLeft" => go(now.map_or(to, |at| at - step)),
            "ArrowRight" => go(now.map_or(from, |at| at + step)),
            "Home" => go(from),
            "End" => go(to),
            "PageUp" => cursor.move_by(-0.5),
            "PageDown" => cursor.move_by(0.5),
            "+" | "=" => cursor.zoom(2.0),
            "-" => cursor.zoom(0.5),
            "0" => cursor.show_all(),
            "Escape" if now.is_some() => {
                cursor.at.set(None);
                said.set(String::new());
            }
            _ => return,
        }
        ev.prevent_default();
    };
    let crosshair = {
        let h = coord(geom.with_untracked(|g| g.height));
        move || {
            values.with(|v| {
                let (_, read) = v.as_ref().filter(|(on, _)| *on)?;
                let x = pct(read.x / 10.0);
                let dots = read
                    .rows
                    .iter()
                    .filter_map(|row| {
                        let y = coord(row.y?);
                        Some(view! {
                            <circle
                                class=slot_class("chart-newest", row.slot)
                                cx=x.clone()
                                cy=y
                                r="4"
                            ></circle>
                        })
                    })
                    .collect_view();
                Some(view! {
                    <line class="chart-cursor" x1=x.clone() x2=x.clone() y1="0" y2=h.clone()></line>
                    {dots}
                })
            })
        }
    };
    let read_out = cursor.map(|_| {
        view! {
            <p class="chart-at">
                {move || {
                    values
                        .get()
                        .map(|(_, read)| {
                            let rows = read
                                .rows
                                .into_iter()
                                .map(|row| {
                                    view! {
                                        <span class=slot_class("chart-at-row", row.slot)>
                                            {swatch(Swatch::Line, row.dash)}
                                            <span class="chart-at-name">{row.label}</span>
                                            <span class="chart-at-value">{row.text}</span>
                                        </span>
                                    }
                                })
                                .collect_view();
                            view! {
                                <span class="chart-at-time">{read.time}</span>
                                {rows}
                            }
                        })
                }}
            </p>
        }
    });
    let keys_id = format!("{id}-keys");
    let help = cursor.map(|_| {
        view! {
            <p class="sr-only" id=keys_id.clone()>
                {move || texts().tools.cursor_keys}
            </p>
            <div class="sr-only" role="status">
                {move || said.get()}
            </div>
        }
    });

    let say = throttled(SAY_MS, move || geom.track());
    let summary = Memo::new(move |_| {
        say.track();
        // At once in another language and when it stops, else every other second.
        lang();
        held.track();
        geom.with_untracked(|g| g.summary.clone())
    });
    let empty = Memo::new(move |_| geom.with(|g| g.empty));
    let y_ticks = Memo::new(move |_| geom.with(|g| g.y_ticks.clone()));
    let x_ticks = Memo::new(move |_| geom.with(|g| g.x_ticks.clone()));
    let mark_lines = Memo::new(move |_| geom.with(|g| g.marks.clone()));
    let limit_lines = Memo::new(move |_| geom.with(|g| g.limits.clone()));
    let ends_width = Memo::new(move |_| geom.with(|g| g.ends_width));
    let ends = Memo::new(move |_| geom.with(|g| g.ends.clone()));
    let shown_height = geom.with_untracked(|g| g.height);
    let h = coord(shown_height);

    let legend = (looks.with_value(Vec::len) >= 2).then(|| {
        let keys = series.with_value(|all| {
            all.iter()
                .zip(looks.get_value())
                .enumerate()
                .map(|(k, (s, (slot, dash)))| {
                    let label = s.label;
                    view! {
                        <li class=slot_class("chart-key", slot) data-s=k.to_string()>
                            {swatch(Swatch::Line, dash)}
                            <span class="chart-key-name">{move || label.get()}</span>
                        </li>
                    }
                })
                .collect_view()
        });
        view! { <ul class="chart-legend">{keys}</ul> }
    });

    let grid = move || {
        y_ticks
            .get()
            .into_iter()
            .map(|tick| {
                let y = coord(tick.y);
                view! {
                    <line
                        class=if tick.zero { "chart-gridline chart-zero" } else { "chart-gridline" }
                        x1="0"
                        x2="1000"
                        y1=y.clone()
                        y2=y
                    ></line>
                }
            })
            .collect_view()
    };
    let across = move || {
        limit_lines
            .get()
            .into_iter()
            .map(|limit| {
                let y = coord(limit.y);
                view! { <line class="chart-limit" x1="0" x2="1000" y1=y.clone() y2=y></line> }
            })
            .collect_view()
    };
    let down = {
        let h = h.clone();
        move || {
            mark_lines
                .get()
                .into_iter()
                .map(|mark| {
                    let x = coord(mark.x);
                    let (from, h) = (coord(mark.text_y.map_or(0.0, |y| y - 9.0)), h.clone());
                    view! { <line class="chart-mark" x1=x.clone() x2=x y1=from y2=h></line> }
                })
                .collect_view()
        }
    };
    let paths = looks
        .get_value()
        .into_iter()
        .enumerate()
        .map(|(k, (slot, dash))| {
            let d = move || geom.with(|g| g.series[k].d.clone());
            view! {
                <g class=slot_dash_class("chart-series", slot, dash) data-s=k.to_string()>
                    <path class="chart-path" d=d></path>
                </g>
            }
        })
        .collect_view();
    // What must not stretch with the plot: the names of the lines, the newest points.
    let names = move || {
        let marks = mark_lines
            .get()
            .into_iter()
            .filter_map(|mark| {
                let y = coord(mark.text_y?);
                let (anchor, dx) = if mark.before {
                    ("end", "-4")
                } else {
                    ("start", "4")
                };
                Some(view! {
                    <text class="chart-note" x=pct(mark.x / 10.0) dx=dx y=y text-anchor=anchor>
                        {mark.label}
                    </text>
                })
            })
            .collect_view();
        let limits = limit_lines
            .get()
            .into_iter()
            .map(|limit| {
                view! {
                    <text class="chart-note" x="0" dx="4" y=coord(limit.text_y)>
                        {limit.label}
                    </text>
                }
            })
            .collect_view();
        view! {
            {marks}
            {limits}
        }
    };
    let dots = move || {
        geom.with(|g| {
            g.series
                .iter()
                .filter_map(|s| {
                    let (x, y, _) = s.last.as_ref()?;
                    Some(view! {
                        <circle
                            class=slot_class("chart-newest", s.slot)
                            cx=pct(x / 10.0)
                            cy=coord(*y)
                            r="4"
                        ></circle>
                    })
                })
                .collect_view()
        })
    };
    let end_labels = move || {
        ends.get()
            .into_iter()
            .map(|end| {
                view! {
                    <text
                        class=slot_class("chart-end", end.slot)
                        data-s=end.series.to_string()
                        x="6"
                        y=coord(end.y)
                        dy="0.32em"
                    >
                        {end.text}
                    </text>
                }
            })
            .collect_view()
    };
    let button = pause_button.then(|| {
        view! {
            <IconButton
                icon=Signal::derive(move || if paused.get() { Icon::Play } else { Icon::Pause })
                label=Signal::derive(move || {
                    let t = texts().charts;
                    if paused.get() { t.go_on } else { t.pause }.to_string()
                })
                on_click=Callback::new(move |()| paused.update(|on| *on = !*on))
            />
        }
    });

    view! {
        <figure
            class=class_of("chart chart-now", class)
            id=id.clone()
            aria-labelledby=title_id.clone()
            tabindex=cursor.map(|_| "0")
            aria-describedby=cursor.map(|_| keys_id)
            on:keydown=key
        >
            <figcaption class="chart-title chart-head">
                <span id=title_id.clone()>{move || title.get()}</span>
                {move || {
                    paused
                        .get()
                        .then(|| view! { <span class="chart-paused">{texts().charts.paused}</span> })
                }}
                {button}
            </figcaption>
            <p class="sr-only" id=sum_id.clone()>
                {move || summary.get()}
            </p>
            {help}
            {legend}
            {read_out}
            <div class="chart-grid">
                <svg class="chart-y" width="52" height=h.clone() aria-hidden="true">
                    {move || {
                        y_ticks
                            .get()
                            .into_iter()
                            .map(|tick| {
                                view! {
                                    <text x="46" y=coord(tick.y) dy="0.32em" text-anchor="end">
                                        {tick.text}
                                    </text>
                                }
                            })
                            .collect_view()
                    }}
                </svg>
                <div
                    class=if cursor.is_some() { "chart-plot points" } else { "chart-plot" }
                    node_ref=plot
                    on:pointerdown=move |ev| pointed(ev, true)
                    on:pointermove=move |ev| pointed(ev, false)
                    on:pointerup=lifted
                    on:pointercancel=lifted
                    on:pointerleave=left
                    on:wheel=wheel
                >
                    <svg
                        class="chart-lines"
                        viewBox=format!("0 0 1000 {h}")
                        preserveAspectRatio="none"
                        width="100%"
                        height=h.clone()
                        role="img"
                        aria-labelledby=format!("{title_id} {sum_id}")
                    >
                        {grid}
                        {across}
                        {down}
                        {paths}
                    </svg>
                    <svg class="chart-over" width="100%" height=h.clone() aria-hidden="true">
                        {names}
                        {dots}
                        {crosshair}
                    </svg>
                    {move || {
                        empty
                            .get()
                            .then(|| {
                                view! {
                                    <p class="chart-empty" aria-hidden="true">
                                        {texts().charts.no_values}
                                    </p>
                                }
                            })
                    }}
                </div>
                <svg
                    class="chart-ends"
                    width=move || coord(ends_width.get())
                    height=h.clone()
                    aria-hidden="true"
                >
                    {end_labels}
                </svg>
                <svg class="chart-x" width="100%" height="18" aria-hidden="true">
                    {move || {
                        x_ticks
                            .get()
                            .into_iter()
                            .map(|tick| {
                                view! {
                                    <text x=pct(tick.pct) y="13" text-anchor="middle">
                                        {tick.text}
                                    </text>
                                }
                            })
                            .collect_view()
                    }}
                </svg>
            </div>
        </figure>
    }
}

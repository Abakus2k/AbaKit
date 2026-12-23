//! A chart that grows while it is shown (0.10.0): [`LiveChart`] draws up to a few series over seconds
//! with the geometry of [`aba_core::chart::live()`], the same markup the maud twin writes.
//!
//! The app appends to a signal of points as often as it likes; the chart looks at it five times a
//! second at most, reads the points where they are (nothing is copied) and writes one path per
//! series. A quarter of an hour at ten points a second costs about as much per drawing as a
//! minute does.
//!
//! With `fill` the whole figure is as high as its container, and the plot takes what is left. No
//! loop can form between the drawing and its measure: the drawings of the plot's row lie out of
//! the flow, so only the box decides how high the row is (`div.chart-least` gives it its natural
//! height where the box has none).

use std::sync::Arc;

use leptos::html;
use leptos::prelude::*;

use aba_core::chart::{
    Dash, LiveGeom, LiveLine, LiveSpec, Size, Slot, coord, live, live_cursor, live_height,
    moved_range,
};
pub use aba_core::chart::{LiveLimit, LiveMark};
use wasm_bindgen::JsCast;

use super::cursor::{ChartCursor, Has, range_text};
use super::line::view_x;
use super::{Swatch, chart_id, class_of, pct, slot_class, slot_dash_class, swatch};
use crate::fingers::{Fingers, Went};
use crate::icon::{Icon, icon as draw};
use crate::lang::{lang, texts};
use crate::util::{active_element, on_size, throttled};
use crate::widgets::button::IconButton;
use crate::widgets::common::focus_soon;

/// The least time between two drawings.
const DRAW_MS: f64 = 200.0;
/// The least time between two changes of what a screen reader finds.
const SAY_MS: f64 = 2000.0;

/// The points of each series, and the second it was, when the chart stopped.
type Held = Arc<(Vec<Vec<(f64, f64)>>, Option<f64>)>;

/// One series of a [`LiveChart`]: its name, its points, its colour and its dash.
#[derive(Clone)]
pub struct LiveSeries {
    label: Signal<String>,
    points: Signal<Vec<(f64, f64)>>,
    slot: Option<Slot>,
    dash: Dash,
    end_label: bool,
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
            end_label: true,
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

    /// `false`: no last value beside the plot (0.11.0). A series whose last value is older than
    /// the chart's `gap` has none in any case.
    pub fn end_label(mut self, on: bool) -> LiveSeries {
        self.end_label = on;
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
    /// The value axis never goes below this (0.11.0): a lower value is drawn at the lower edge
    /// and still written as it is.
    #[prop(optional, into)]
    floor: MaybeProp<f64>,
    /// The height of the plot in px, 40 at least. With `fill` it is the height where the
    /// container has none.
    #[prop(default = 200.0)]
    height: f64,
    /// The whole figure, with its title, legend, read-out and time axis, is as high as its
    /// container, and the plot takes what is left (0.12.0). The container is the app's: give the
    /// chart a box of its own with a height. In a box too low for all of it the plot stays 40 px
    /// high and the chart runs out at the bottom. Without a height the plot is `height` px high.
    /// While it stands still the word "Paused" shows in the plot's upper corner and moves nothing.
    #[prop(optional)]
    fill: bool,
    /// `false`: the title and the legend are for screen readers only and take no room, and there
    /// is no pause button (it would be one nobody sees): a page that needs it drives `paused`.
    /// While the chart stands still the word "Paused" shows in the plot's upper corner (0.12.0).
    /// With two series or more the page itself says which line is which.
    #[prop(default = true)]
    head: bool,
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
    // The plot's height: the one asked for, or what the box of a filling chart leaves.
    let measured = RwSignal::new(live_height(height));
    let plot = NodeRef::<html::Div>::new();
    on_size(plot, move |_, _| {
        // The plot's own px, which a page that is shown larger (CSS `zoom`) does not change.
        let Some(el) = plot.get_untracked() else {
            return;
        };
        let (w, h) = (f64::from(el.client_width()), f64::from(el.client_height()));
        if w > 0.0 && (w - width.get_untracked()).abs() >= 1.0 {
            width.set(w);
        }
        if fill && h > 0.0 && (h - measured.get_untracked()).abs() >= 1.0 {
            measured.set(h);
        }
    });

    let looks: Vec<(Slot, Dash)> = series
        .iter()
        .enumerate()
        .map(|(k, s)| (s.slot.unwrap_or_else(|| Slot::nth(k)), s.dash))
        .collect();
    let quiet: Vec<usize> = series
        .iter()
        .enumerate()
        .filter_map(|(k, s)| (!s.end_label).then_some(k))
        .collect();
    let series = StoredValue::new(series);
    let looks = StoredValue::new(looks);
    let turn = throttled(DRAW_MS, move || {
        series.with_value(|all| all.iter().for_each(|s| s.points.track()));
        now.track();
    });
    // What was shown when it was stopped: a copy, so it stays also when the app drops old
    // points while it stands still.
    let held = Memo::new(move |_| {
        paused.get().then(|| {
            let points: Vec<Vec<(f64, f64)>> = series.with_value(|all| {
                all.iter()
                    .map(|s| s.points.with_untracked(Clone::clone))
                    .collect()
            });
            Arc::new((points, now.get_untracked()))
        })
    });
    // A zoom that stays at the newest second would run away from a chart that stands still.
    if let Some(cursor) = cursor {
        Effect::new(move |_| {
            if paused.get() {
                cursor.follow.set(false);
            }
        });
    }
    // The series as the geometry takes them: none of their points is copied.
    let with_lines = move |held: Option<Held>, f: &mut dyn FnMut(&[LiveLine<'_>])| {
        series.with_value(|all| {
            let labels: Vec<String> = all.iter().map(|s| s.label.get()).collect();
            let points: Vec<_> = match &held {
                Some(_) => Vec::new(),
                None => all.iter().map(|s| s.points.read_untracked()).collect(),
            };
            let looks = looks.get_value();
            let lines: Vec<LiveLine<'_>> = labels
                .iter()
                .zip(&looks)
                .enumerate()
                .map(|(k, (label, (slot, dash)))| LiveLine {
                    label,
                    slot: *slot,
                    dash: *dash,
                    points: match &held {
                        Some(held) => &held.0[k],
                        None => &points[k],
                    },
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
            now: (held.as_ref()).map_or_else(|| now.get_untracked(), |held| held.1),
            gap,
            marks: marks.get(),
            limits: limits.get(),
            size: Size::new(width.get(), if fill { measured.get() } else { height }),
            ends_width: before.map_or(0.0, |g| g.ends_width),
            floor: floor.get(),
            no_end_label: quiet.clone(),
        };
        let mut drawn = None;
        with_lines(held, &mut |lines| drawn = Some(live(&spec, lines)));
        drawn.unwrap_or_else(|| live(&spec, &[]))
    });

    // ---- the shared cursor ----
    if let Some(cursor) = cursor {
        let chart = cursor.join();
        Effect::new(move |_| {
            let window = window.get();
            let has = |g: &LiveGeom| {
                (!g.empty).then_some(Has {
                    whole: g.whole,
                    window,
                })
            };
            cursor.note(chart, geom.with(has));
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
            cursor.hovered.set(ev.pointer_type() == "mouse");
            cursor.at.set(Some(at));
        }
    };
    let lifted = move |ev: web_sys::PointerEvent| {
        fingers.update_value(|f| f.up(ev.pointer_id()));
    };
    // The finger scrolled the page: it did not mean to read anything.
    let cancelled = move |ev: web_sys::PointerEvent| {
        fingers.update_value(|f| f.up(ev.pointer_id()));
        if let Some(cursor) = cursor.filter(|_| ev.pointer_type() != "mouse") {
            cursor.at.set(None);
        }
    };
    let left = move |ev: web_sys::PointerEvent| {
        fingers.update_value(|f| f.up(ev.pointer_id()));
        // A finger that lifts leaves the values it read.
        if let Some(cursor) = cursor.filter(|_| ev.pointer_type() == "mouse") {
            cursor.at.set(None);
            cursor.hovered.set(false);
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
        // The seconds the arrows walk: what is shown, as far as this chart has points. Where
        // they all end before the part shown (another chart goes on), the arrows walk that part.
        let (from, to) = geom.with_untracked(|g| {
            let (from, to) = g.shown;
            (
                from,
                if g.whole.1 < from {
                    to
                } else {
                    to.min(g.whole.1)
                },
            )
        });
        let step = (to - from) / if ev.shift_key() { 10.0 } else { 100.0 };
        let now = cursor
            .at
            .get_untracked()
            .filter(|at| (from..=to).contains(at));
        let go = |at: f64| {
            cursor.hovered.set(false);
            cursor.at.set(Some(at.max(from).min(to)));
            say_values();
        };
        // What a zoom shows now, for a screen reader: the cursor's values are not said again.
        let zoomed = |act: &dyn Fn()| {
            act();
            said.set(range_text(geom.with_untracked(|g| g.shown)));
        };
        match ev.key().as_str() {
            "ArrowLeft" => go(now.map_or(to, |at| at - step)),
            "ArrowRight" => go(now.map_or(from, |at| at + step)),
            "Home" => go(from),
            "End" => go(to),
            "PageUp" => zoomed(&|| cursor.move_by(-0.5)),
            "PageDown" => zoomed(&|| cursor.move_by(0.5)),
            "+" | "=" => zoomed(&|| cursor.zoom(2.0)),
            "-" => zoomed(&|| cursor.zoom(0.5)),
            "0" => zoomed(&|| cursor.show_all()),
            "Escape" if now.is_some() => {
                cursor.at.set(None);
                said.set(String::new());
            }
            _ => return,
        }
        ev.prevent_default();
    };
    // The height of the drawings, as text: it changes with the box of a filling chart.
    let h = Memo::new(move |_| coord(geom.with(|g| g.height)));
    let crosshair = {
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
                    <line class="chart-cursor" x1=x.clone() x2=x.clone() y1="0" y2=h.get()></line>
                    {dots}
                })
            })
        }
    };
    let figure = NodeRef::<html::Figure>::new();
    // A cursor that stays (a finger, a key, the app) can be put away where it is read.
    let close = cursor.map(|cursor| {
        let stays = Memo::new(move |_| cursor.at.get().is_some() && !cursor.hovered.get());
        let put_away = move |ev: web_sys::MouseEvent| {
            // The focus is on the button that goes away (a key, a screen reader's tap): the
            // chart takes it.
            let focused = ev
                .current_target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .is_some_and(|button| active_element().as_ref() == Some(&button));
            if let Some(figure) = figure.get_untracked().filter(|_| focused) {
                focus_soon(figure.unchecked_into());
            }
            cursor.at.set(None);
            said.set(String::new());
        };
        move || {
            stays.get().then(|| {
                view! {
                    <button
                        class="icon-btn chart-at-close"
                        type="button"
                        aria-label=move || texts().tools.cursor_close
                        title=move || texts().tools.cursor_close
                        on:click=put_away
                    >
                        {draw(Icon::Close)}
                    </button>
                }
            })
        }
    });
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
                {close}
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
        let class = if head {
            "chart-legend"
        } else {
            "chart-legend sr-only"
        };
        view! { <ul class=class>{keys}</ul> }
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
    let down = move || {
        let h = h.get();
        mark_lines
            .get()
            .into_iter()
            .map(|mark| {
                let x = coord(mark.x);
                let (from, h) = (coord(mark.text_y.map_or(0.0, |y| y - 9.0)), h.clone());
                view! { <line class="chart-mark" x1=x.clone() x2=x y1=from y2=h></line> }
            })
            .collect_view()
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
    // Without the head the button would be one nobody sees.
    let button = (head && pause_button).then(|| {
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

    // Said in the title's row; in the plot's upper corner, where it takes no room, of a chart without
    // a head and of one that fills its box: a title that wraps for it would push the plot down.
    let in_plot = fill || !head;
    let chip = move || {
        paused
            .get()
            .then(|| view! { <span class="chart-paused">{texts().charts.paused}</span> })
    };
    let still = in_plot.then_some(chip);
    // The row's natural height and the width of the last values, for a filling chart.
    let least = fill.then(|| {
        view! {
            <div class="chart-least" aria-hidden="true">
                <svg width=move || coord(ends_width.get()) height=coord(live_height(height))></svg>
            </div>
        }
    });

    view! {
        <figure
            node_ref=figure
            class=class_of(if fill { "chart chart-now fill" } else { "chart chart-now" }, class)
            id=id.clone()
            aria-labelledby=title_id.clone()
            tabindex=cursor.map(|_| "0")
            aria-describedby=cursor.map(|_| keys_id)
            on:keydown=key
        >
            <figcaption class=if head { "chart-title chart-head" } else { "chart-title chart-head sr-only" }>
                <span id=title_id.clone()>{move || title.get()}</span>
                {(!in_plot).then_some(chip)}
                {button}
            </figcaption>
            <p class="sr-only" id=sum_id.clone()>
                {move || summary.get()}
            </p>
            {help}
            {legend}
            {read_out}
            <div class="chart-grid">
                <svg class="chart-y" width="52" height=move || h.get() aria-hidden="true">
                    {move || {
                        y_ticks
                            .get()
                            .into_iter()
                            .filter(|tick| !tick.text.is_empty())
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
                    on:pointercancel=cancelled
                    on:pointerleave=left
                    on:wheel=wheel
                >
                    <svg
                        class="chart-lines"
                        viewBox=move || format!("0 0 1000 {}", h.get())
                        preserveAspectRatio="none"
                        width="100%"
                        height=move || h.get()
                        role="img"
                        aria-labelledby=format!("{title_id} {sum_id}")
                    >
                        {grid}
                        {across}
                        {down}
                        {paths}
                    </svg>
                    <svg class="chart-over" width="100%" height=move || h.get() aria-hidden="true">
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
                    {still}
                </div>
                <svg
                    class="chart-ends"
                    width=move || coord(ends_width.get())
                    height=move || h.get()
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
                {least}
            </div>
        </figure>
    }
}

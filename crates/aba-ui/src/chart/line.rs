//! The line chart: [`LineChart`] turns a [`LineSpec`] (a signal) into the markup of docs/charts.md,
//! section 2 (LineChart), the same SVG the maud twin writes.
//!
//! Reactive: `spec` and `visible` are signals. A new spec redraws the chart; `visible` holds which
//! lines are shown (the legend's checkboxes write it; an index past its end is shown). The tooltip
//! is Rust: pointer hover, tap and drag show the read-out of the nearest x, and the focused figure
//! takes Left and Right (one x), Home and End (first and last) and Escape (hide); the keys also
//! write the read-out into the polite live region. The pure parts of that (`view_x`,
//! `nearest_slot`, `key_move`, `live_text`) are functions with host tests.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use aba_core::chart::{HoverSlot, LineSpec, XAxis, XTick, YTick, coord, line};
use aba_core::texts;

use super::{
    Swatch, cell_text, chart_id, class_of, empty_figure, pct, slot_class, slot_dash_class, swatch,
    values_disclosure,
};

/// How many legend entries get a checkbox (docs/charts.md, section 4): a key from the 17th on is
/// a swatch and a name, without a control that does nothing.
const TOGGLES: usize = 16;

/// Whether series `index` is shown: an index `visible` does not reach is shown.
pub(crate) fn is_shown(visible: &[bool], index: usize) -> bool {
    visible.get(index).copied().unwrap_or(true)
}

/// The x in view-box units (0 to 1000) of a pointer at `client_x`, in a plot whose box starts at
/// `left` and is `width` px wide. A box without a width gives the middle.
pub(crate) fn view_x(client_x: f64, left: f64, width: f64) -> f64 {
    if width.is_finite() && width > 0.0 && client_x.is_finite() {
        ((client_x - left) / width * 1000.0).clamp(0.0, 1000.0)
    } else {
        500.0
    }
}

/// The index of the slot whose crosshair is nearest to `x` (view-box units); the lower index
/// wins a tie. `None` for a chart without slots.
pub(crate) fn nearest_slot(slots: &[HoverSlot], x: f64) -> Option<usize> {
    let mut best: Option<(f64, usize)> = None;
    for slot in slots {
        let distance = (slot.x - x).abs();
        if best.is_none_or(|(d, i)| distance < d || (distance == d && slot.i < i)) {
            best = Some((distance, slot.i));
        }
    }
    best.map(|(_, i)| i)
}

/// The slot indexes from left to right (the order the keys step in).
pub(crate) fn left_to_right(slots: &[HoverSlot]) -> Vec<usize> {
    let mut order: Vec<&HoverSlot> = slots.iter().collect();
    order.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.i.cmp(&b.i)));
    order.into_iter().map(|slot| slot.i).collect()
}

/// What a key does to the read-out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Move {
    Show(usize),
    Hide,
}

/// The key's effect on the figure, given the slot shown now and the slot indexes `order`ed from
/// left to right: Right and Left step (they stop at the ends; with nothing shown Right starts at
/// the first and Left at the last), Home and End jump, Escape hides; any other key is none.
pub(crate) fn key_move(key: &str, current: Option<usize>, order: &[usize]) -> Option<Move> {
    if key == "Escape" {
        return Some(Move::Hide);
    }
    let (first, last) = (*order.first()?, *order.last()?);
    let at = current.and_then(|c| order.iter().position(|i| *i == c));
    match key {
        "Home" => Some(Move::Show(first)),
        "End" => Some(Move::Show(last)),
        "ArrowRight" => Some(Move::Show(match at {
            Some(p) => order[(p + 1).min(order.len() - 1)],
            None => first,
        })),
        "ArrowLeft" => Some(Move::Show(match at {
            Some(p) => order[p.saturating_sub(1)],
            None => last,
        })),
        _ => None,
    }
}

/// What the live region says for a slot: the x and the rows of the lines that are shown, high to
/// low ("16 Dec 2026: 2.1 A, 1.4 B").
pub(crate) fn live_text(slot: &HoverSlot, visible: &[bool]) -> String {
    let rows: Vec<String> = slot
        .rows
        .iter()
        .filter(|row| is_shown(visible, row.series))
        .map(|row| format!("{} {}", row.text, row.label))
        .collect();
    if rows.is_empty() {
        slot.label.clone()
    } else {
        format!("{}: {}", slot.label, rows.join(", "))
    }
}

/// The read-out of one x: its head and one row per series that has a value. The markup of the
/// `<template data-i>` and of the open `.chart-tip` alike.
fn read_out(slot: &HoverSlot) -> impl IntoView + use<> {
    let rows = (!slot.rows.is_empty()).then(|| {
        let rows = slot
            .rows
            .iter()
            .map(|row| {
                view! {
                    <li class=slot_class("chart-tip-row", row.slot) data-s=row.series.to_string()>
                        {swatch(Swatch::Line, row.dash)}
                        <span class="chart-tip-name">{row.label.clone()}</span>
                        <span class="chart-tip-value">{row.text.clone()}</span>
                    </li>
                }
            })
            .collect_view();
        view! { <ul class="chart-tip-rows">{rows}</ul> }
    });
    view! {
        <p class="chart-tip-head">{slot.label.clone()}</p>
        {rows}
    }
}

fn y_axis(ticks: &[YTick], height: f64) -> impl IntoView + use<> {
    let texts = ticks
        .iter()
        .map(|tick| {
            view! {
                <text x="46" y=coord(tick.y) dy="0.32em" text-anchor="end">{tick.text.clone()}</text>
            }
        })
        .collect_view();
    view! {
        <svg class="chart-y" width="52" height=coord(height) aria-hidden="true">{texts}</svg>
    }
}

fn x_axis(ticks: &[XTick]) -> impl IntoView + use<> {
    let texts = ticks
        .iter()
        .map(|tick| {
            view! {
                <text
                    class=tick.phone.then_some("chart-minor")
                    x=pct(tick.pct)
                    y="13"
                    text-anchor=tick.anchor.as_str()
                >
                    {tick.text.clone()}
                </text>
            }
        })
        .collect_view();
    view! { <svg class="chart-x" width="100%" height="18" aria-hidden="true">{texts}</svg> }
}

/// A line chart: one line per series over an x axis of labels or calendar days, with a legend
/// that shows and hides lines, a read-out per x, and every value as a table.
///
/// ```ignore
/// let spec = Signal::derive(move || {
///     LineSpec::new(Lang::English, XAxis::Days(days.get()), series.get())
///         .unit(Unit::new(|v, d| format!("{v:.0$} kg", usize::from(d))))
/// });
/// view! { <LineChart title="Weight" spec=spec /> }
/// ```
#[component]
pub fn LineChart(
    /// The chart's title: its caption, the name of the plot and of the Values table.
    #[prop(into)]
    title: Signal<String>,
    /// What to draw. A new value redraws the chart.
    #[prop(into)]
    spec: Signal<LineSpec>,
    /// Which lines are shown, by index in the spec (`false` hides one); an index past the end is
    /// shown. The legend's checkboxes write it and the hiding is done through them (CSS `:has()`), so it
    /// works with the built-in legend and for the first 16 series only. Without it the chart keeps its own.
    #[prop(optional)]
    visible: Option<RwSignal<Vec<bool>>>,
    /// The legend with a checkbox per series (for two series or more); `false` leaves the legend
    /// to the app.
    #[prop(default = true)]
    legend: bool,
    /// The Values table inside a disclosure; `false` where the app shows one for a whole page.
    #[prop(default = true)]
    values_table: bool,
    /// The head of the Values table's first column; "When" on a time axis and the chart's title
    /// on a category axis without one.
    #[prop(optional, into)]
    heading: MaybeProp<String>,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = chart_id(id);
    let visible = visible.unwrap_or_else(|| RwSignal::new(Vec::new()));
    let geom = Memo::new(move |_| line(&spec.get()));
    // the x whose read-out shows, and what the live region says (the keys write it)
    let active = RwSignal::new(None::<usize>);
    let live = RwSignal::new(String::new());
    let plot = NodeRef::<html::Div>::new();
    let tip = NodeRef::<html::Div>::new();

    // a new chart forgets the read-out of the old one
    Effect::new(move |_| {
        geom.track();
        active.set(None);
        live.set(String::new());
    });

    // shows the read-out of slot `i`; `from_y` is where the pointer is in the plot (px from its
    // top), none for a key (then the highest row); `say` writes the live region
    let show = move |i: usize, from_y: Option<f64>, say: bool| {
        let placed = geom.with_untracked(|g| {
            g.slots.iter().find(|s| s.i == i).map(|slot| {
                let y = from_y
                    .or_else(|| {
                        let shown = visible.get_untracked();
                        slot.rows
                            .iter()
                            .find(|row| is_shown(&shown, row.series))
                            .or(slot.rows.first())
                            .map(|row| row.y)
                    })
                    .unwrap_or(0.0);
                (
                    pct(slot.x / 10.0),
                    coord(y),
                    live_text(slot, &visible.get_untracked()),
                )
            })
        });
        let Some((x, y, said)) = placed else {
            return;
        };
        if let Some(tip) = tip.get_untracked() {
            let style = web_sys::HtmlElement::style(&tip);
            let _ = style.set_property("--tip-x", &x);
            let _ = style.set_property("--tip-y", &format!("{y}px"));
        }
        active.set(Some(i));
        if say {
            live.set(said);
        }
    };
    let hide = move || {
        active.set(None);
        live.set(String::new());
    };

    // pointer: hover for a mouse, tap and drag for a finger or a pen
    let on_point = move |ev: ev::PointerEvent| {
        let Some(plot) = plot.get_untracked() else {
            return;
        };
        let rect = plot.get_bounding_client_rect();
        let x = view_x(f64::from(ev.client_x()), rect.left(), rect.width());
        if let Some(i) = geom.with_untracked(|g| nearest_slot(&g.slots, x)) {
            show(i, Some(f64::from(ev.client_y()) - rect.top()), false);
        }
    };
    let on_leave = move |ev: ev::PointerEvent| {
        // a finger leaves when it lifts: the tap's read-out stays until the next tap
        if ev.pointer_type() == "mouse" {
            hide();
        }
    };
    let on_key = move |ev: ev::KeyboardEvent| {
        // a key on a legend checkbox is the checkbox's
        if ev
            .target()
            .is_some_and(|t| t.dyn_ref::<web_sys::HtmlInputElement>().is_some())
        {
            return;
        }
        let order = geom.with_untracked(|g| left_to_right(&g.slots));
        match key_move(&ev.key(), active.get_untracked(), &order) {
            Some(Move::Show(i)) => {
                ev.prevent_default();
                show(i, None, true);
            }
            Some(Move::Hide) => {
                ev.prevent_default();
                hide();
            }
            None => {}
        }
    };

    let body = {
        let id = id.clone();
        move || {
            let geom = geom.get();
            let spec = spec.get();
            let t = texts(spec.lang).charts;
            let title_id = format!("{id}-title");
            let sum_id = format!("{id}-sum");
            let many = legend && spec.series.len() >= 2;
            let has_ends = !geom.ends.is_empty();

            let legend = many.then(|| {
                let keys = geom
                    .series
                    .iter()
                    .map(|s| {
                        let index = s.index;
                        let toggle = (index < TOGGLES).then(|| {
                            view! {
                                <input
                                    type="checkbox"
                                    class="chart-toggle"
                                    checked=move || is_shown(&visible.get(), index)
                                    prop:checked=move || is_shown(&visible.get(), index)
                                    on:change=move |ev| {
                                        let on = event_target_checked(&ev);
                                        visible.update(|v| {
                                            if v.len() <= index {
                                                v.resize(index + 1, true);
                                            }
                                            v[index] = on;
                                        });
                                    }
                                />
                            }
                        });
                        let value = s.last_text.clone().filter(|_| has_ends).map(|last| {
                            view! { <span class="chart-key-value">{last}</span> }
                        });
                        view! {
                            <label class=slot_class("chart-key", s.slot) data-s=index.to_string()>
                                {toggle}
                                {swatch(Swatch::Line, s.dash)}
                                <span class="chart-key-name">{s.label.clone()}</span>
                                {value}
                            </label>
                        }
                    })
                    .collect_view();
                view! {
                    <fieldset class="chart-legend">
                        <legend class="sr-only">{t.legend}</legend>
                        {keys}
                    </fieldset>
                }
            });

            let height = coord(geom.height);
            let gridlines = geom
                .y_ticks
                .iter()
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
                .collect_view();
            let series = geom
                .series
                .iter()
                .map(|s| {
                    let area = s
                        .area
                        .clone()
                        .map(|d| view! { <path class="chart-area" d=d></path> });
                    let path = (!s.d.is_empty())
                        .then(|| view! { <path class="chart-path" d=s.d.clone()></path> });
                    view! {
                        <g
                            class=slot_dash_class("chart-series", s.slot, s.dash)
                            data-s=s.index.to_string()
                        >
                            {area}
                            {path}
                        </g>
                    }
                })
                .collect_view();
            let hits = geom
                .slots
                .iter()
                .map(|slot| {
                    let i = slot.i;
                    let x = coord(slot.x);
                    let dots = slot
                        .rows
                        .iter()
                        .map(|row| {
                            let y = coord(row.y);
                            view! {
                                <line
                                    class=slot_class("chart-dot", row.slot)
                                    data-s=row.series.to_string()
                                    x1=x.clone()
                                    x2=x.clone()
                                    y1=y.clone()
                                    y2=y
                                ></line>
                            }
                        })
                        .collect_view();
                    view! {
                        <g class="chart-hit" class:on=move || active.get() == Some(i) data-i=i.to_string()>
                            <rect
                                class="chart-band"
                                x=coord(slot.x0)
                                y="0"
                                width=coord(slot.x1 - slot.x0)
                                height=height.clone()
                            >
                                <title>{slot.title.clone()}</title>
                            </rect>
                            <line class="chart-cross" x1=x.clone() x2=x y1="0" y2=height.clone()></line>
                            {dots}
                        </g>
                    }
                })
                .collect_view();
            let ends = has_ends.then(|| {
                let labels = geom
                    .ends
                    .iter()
                    .map(|end| {
                        view! {
                            <text
                                class=slot_class("chart-end", end.slot)
                                data-s=end.series.to_string()
                                x="6"
                                y=coord(end.y)
                                dy="0.32em"
                            >
                                {end.text.clone()}
                            </text>
                        }
                    })
                    .collect_view();
                view! {
                    <svg
                        class="chart-ends"
                        width=coord(geom.ends_width)
                        height=height.clone()
                        aria-hidden="true"
                    >
                        {labels}
                    </svg>
                }
            });
            let templates = geom
                .slots
                .iter()
                .map(|slot| view! { <template data-i=slot.i.to_string()>{read_out(slot)}</template> })
                .collect_view();

            // the Values table: the x, then one column per series
            let first = heading.get().unwrap_or_else(|| match spec.x {
                XAxis::Days(_) => t.when.to_string(),
                XAxis::Labels(_) => title.get(),
            });
            let table = values_table.then(|| {
                let mut head = vec![first];
                head.extend(spec.series.iter().map(|s| s.label.clone()));
                let rows: Vec<Vec<String>> = geom
                    .slots
                    .iter()
                    .map(|slot| {
                        let mut row = vec![slot.label.clone()];
                        row.extend(
                            spec.series
                                .iter()
                                .map(|s| cell_text(&spec.unit, s.at(slot.i), spec.digits)),
                        );
                        row
                    })
                    .collect();
                values_disclosure(spec.lang, &id, title, head, rows)
            });

            let tip_slots = geom.slots.clone();
            let tip_content = move || {
                active
                    .get()
                    .and_then(|i| tip_slots.iter().find(|slot| slot.i == i).map(read_out))
            };
            view! {
                <p class="sr-only" id=sum_id.clone()>{geom.summary.clone()}</p>
                {legend}
                <div class="chart-grid">
                    {y_axis(&geom.y_ticks, geom.height)}
                    <div
                        class="chart-plot"
                        node_ref=plot
                        on:pointermove=on_point
                        on:pointerdown=on_point
                        on:pointerleave=on_leave
                    >
                        <svg
                            class="chart-lines"
                            viewBox=geom.view_box()
                            preserveAspectRatio="none"
                            width="100%"
                            height=height.clone()
                            role="img"
                            aria-labelledby=format!("{title_id} {sum_id}")
                        >
                            {gridlines}
                            {series}
                            {hits}
                        </svg>
                        <div
                            class="chart-tip"
                            aria-hidden="true"
                            hidden=move || active.get().is_none()
                            node_ref=tip
                        >
                            {tip_content}
                        </div>
                    </div>
                    {ends}
                    {x_axis(&geom.x_ticks)}
                </div>
                <div class="chart-live sr-only" role="status" aria-live="polite">
                    {move || live.get()}
                </div>
                {templates}
                {table}
            }
            .into_any()
        }
    };

    // An empty chart is its caption and the sentence; it takes no focus and no keys.
    let empty = Memo::new(move |_| geom.get().empty);
    let title_id = format!("{id}-title");
    let figure = {
        let (id, title_id) = (id.clone(), title_id.clone());
        move || {
            view! {
                <figure
                    class=class_of("chart chart-line", class)
                    id=id.clone()
                    tabindex="0"
                    aria-labelledby=title_id.clone()
                    on:keydown=on_key
                    on:focusout=move |_| hide()
                >
                    <figcaption class="chart-title" id=title_id.clone()>
                        {move || title.get()}
                    </figcaption>
                    {body.clone()}
                </figure>
            }
        }
    };
    move || {
        if empty.get() {
            empty_figure(
                class_of("chart chart-line", class),
                id.clone(),
                title,
                geom.with(|g| g.summary.clone()),
            )
            .into_any()
        } else {
            figure().into_any()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aba_core::chart::{Dash, HoverRow, Slot};

    fn slot(i: usize, x: f64) -> HoverSlot {
        HoverSlot {
            i,
            x0: x - 10.0,
            x1: x + 10.0,
            x,
            label: format!("x{i}"),
            rows: vec![HoverRow {
                series: 0,
                label: "A".into(),
                slot: Slot(1),
                dash: Dash::Solid,
                value: 1.0,
                text: "1.0".into(),
                y: 10.0,
            }],
            title: String::new(),
        }
    }

    #[test]
    fn a_pointer_maps_into_the_view_box() {
        assert_eq!(view_x(150.0, 100.0, 200.0), 250.0);
        assert_eq!(view_x(0.0, 100.0, 200.0), 0.0, "left of the plot");
        assert_eq!(view_x(900.0, 100.0, 200.0), 1000.0, "right of the plot");
        assert_eq!(view_x(5.0, 0.0, 0.0), 500.0, "a box without width");
        assert_eq!(view_x(f64::NAN, 0.0, 100.0), 500.0);
    }

    #[test]
    fn the_nearest_crosshair_wins_and_a_tie_goes_to_the_lower_index() {
        let slots = vec![slot(0, 0.0), slot(1, 500.0), slot(2, 1000.0)];
        assert_eq!(nearest_slot(&slots, 100.0), Some(0));
        assert_eq!(nearest_slot(&slots, 260.0), Some(1));
        assert_eq!(nearest_slot(&slots, 250.0), Some(0), "a tie");
        assert_eq!(nearest_slot(&slots, 990.0), Some(2));
        assert_eq!(nearest_slot(&[], 10.0), None);
        // slots out of order still answer by place
        let unsorted = vec![slot(0, 900.0), slot(1, 100.0)];
        assert_eq!(nearest_slot(&unsorted, 120.0), Some(1));
        assert_eq!(left_to_right(&unsorted), vec![1, 0]);
    }

    #[test]
    fn the_keys_step_stop_at_the_ends_and_jump() {
        let order = [2, 0, 1];
        assert_eq!(key_move("ArrowRight", None, &order), Some(Move::Show(2)));
        assert_eq!(key_move("ArrowLeft", None, &order), Some(Move::Show(1)));
        assert_eq!(key_move("ArrowRight", Some(2), &order), Some(Move::Show(0)));
        assert_eq!(
            key_move("ArrowRight", Some(1), &order),
            Some(Move::Show(1)),
            "stops"
        );
        assert_eq!(
            key_move("ArrowLeft", Some(2), &order),
            Some(Move::Show(2)),
            "stops"
        );
        assert_eq!(key_move("ArrowLeft", Some(1), &order), Some(Move::Show(0)));
        assert_eq!(key_move("Home", Some(1), &order), Some(Move::Show(2)));
        assert_eq!(key_move("End", None, &order), Some(Move::Show(1)));
        assert_eq!(key_move("Escape", Some(1), &order), Some(Move::Hide));
        assert_eq!(key_move("Escape", None, &[]), Some(Move::Hide));
        assert_eq!(key_move("Enter", Some(1), &order), None);
        assert_eq!(
            key_move("ArrowRight", None, &[]),
            None,
            "nothing to step to"
        );
        assert_eq!(
            key_move("ArrowRight", Some(9), &order),
            Some(Move::Show(2)),
            "a lost index starts again"
        );
    }

    #[test]
    fn the_live_text_names_the_x_and_the_lines_that_are_shown() {
        let s = slot(0, 0.0);
        assert_eq!(live_text(&s, &[]), "x0: 1.0 A");
        assert_eq!(live_text(&s, &[false]), "x0", "every line hidden");
    }

    #[test]
    fn an_index_past_the_end_is_shown() {
        assert!(is_shown(&[], 3));
        assert!(is_shown(&[false], 1));
        assert!(!is_shown(&[true, false], 1));
    }
}

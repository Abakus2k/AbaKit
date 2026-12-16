//! The bar charts: [`BarChart`] turns a [`BarSpec`] (a signal) into the markup of docs/charts.md,
//! section 2 (BarChart): ranked (horizontal bars from a zero line, one row each) or grouped
//! (vertical bars, a group per category), the same SVG the maud twin writes.
//!
//! Without state: a bar's `<title>` and a group's band `<title>` are the read-out, the Values
//! table holds every number. A bar without a value, or at zero, writes no path.

use leptos::prelude::*;

use aba_core::chart::{BarGeom, BarLayout, BarSpec, Dash, Slot, ValueTick, bars, coord};
use aba_core::texts;

use super::{
    Swatch, cell_text, chart_id, class_of, empty_figure, listen_for_touch_outside, on_tip_focus_in,
    on_tip_focus_out, on_tip_key, on_tip_leave, on_tip_pointer, pct, slot_class, swatch,
    tick_anchor, values_disclosure,
};

/// The value axis' labels under a ranked chart: one per tick, a phone keeps the ends only
/// (`chart-minor`).
fn value_labels(ticks: &[ValueTick]) -> impl IntoView + use<> {
    let labels = ticks
        .iter()
        .map(|tick| {
            view! {
                <text
                    class=tick.phone.then_some("chart-minor")
                    x=pct(tick.pct)
                    y="13"
                    text-anchor=tick_anchor(tick.pct)
                >
                    {tick.text.clone()}
                </text>
            }
        })
        .collect_view();
    view! { <svg class="chart-x" width="100%" height="18" aria-hidden="true">{labels}</svg> }
}

/// A bar chart: horizontal bars ranked from a zero line (with an optional marker per bar), or
/// vertical bars grouped per category, with a legend for two series or more and every value as a
/// table.
///
/// A ranked chart can have tips (`tips`, or a `tip` callback): hovering, tapping or focusing a row
/// shows its label and value, and the app's extra markup, in a tip; the focused chart takes Up,
/// Down, Home, End and Escape (docs/charts.md, "Tips and lead colours"). `keys` is a static legend
/// above the board for a chart whose rows share a few colours.
///
/// ```ignore
/// let spec = Signal::derive(move || {
///     BarSpec::new(Lang::English, BarLayout::Ranked { rows: rows.get() })
/// });
/// view! { <BarChart title="Spending by category" spec=spec heading="Category" /> }
/// ```
#[component]
pub fn BarChart(
    /// The chart's title: its caption, the name of the plot and of the Values table.
    #[prop(into)]
    title: Signal<String>,
    /// What to draw. A new value redraws the chart.
    #[prop(into)]
    spec: Signal<BarSpec>,
    /// The Values table inside a disclosure; `false` where the app shows one for a whole page.
    #[prop(default = true)]
    values_table: bool,
    /// The head of the Values table's first column (the rows' or the categories' name); the
    /// chart's title without one.
    #[prop(optional, into)]
    heading: MaybeProp<String>,
    /// A ranked chart whose rows have markers (last month): the head of the extra Values column
    /// that holds them. Without it the table has no marker column.
    #[prop(optional, into)]
    marker_heading: MaybeProp<String>,
    /// Tips on a ranked chart: a default tip per row (its label and value). A grouped chart has
    /// its band titles and ignores this.
    #[prop(optional)]
    tips: bool,
    /// The app's markup in the tip of a ranked row: called with the row's `BarRow::id`, `None` for
    /// a row without extra. Turns the tips on.
    #[prop(optional)]
    tip: Option<Callback<String, Option<AnyView>>>,
    /// A static legend above a ranked chart, one key per entry (a swatch in the slot's colour and
    /// the label), for a chart whose rows share a few colours.
    #[prop(optional)]
    keys: Vec<(Slot, String)>,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = chart_id(id);
    let geom = Memo::new(move |_| bars(&spec.get()));
    let title_id = format!("{id}-title");
    let tips = tips || tip.is_some();
    let tipped = move || tips && geom.with(|g| g.ranked);
    let base = move || {
        if tipped() {
            "chart chart-bars ranked has-tips"
        } else if geom.with(|g| g.ranked) {
            "chart chart-bars ranked"
        } else {
            "chart chart-bars grouped"
        }
    };
    {
        let id = id.clone();
        listen_for_touch_outside(id);
    }
    let own_class = move || {
        let class = class_of(base(), class);
        class()
    };

    let body = {
        let id = id.clone();
        move || {
            let geom = geom.get();
            let spec = spec.get();
            let first = heading.get().unwrap_or_else(|| title.get());
            let marker_heading = marker_heading.get_untracked();
            let lang = spec.lang;
            let table_of = |head: Vec<String>, rows: Vec<Vec<String>>| {
                values_table.then(|| values_disclosure(lang, &id, title, head, rows))
            };
            let sum_id = format!("{id}-sum");
            let plot_label = format!("{id}-title {sum_id}");
            let sum = view! { <p class="sr-only" id=sum_id>{geom.summary.clone()}</p> };
            match &spec.layout {
                BarLayout::Ranked { rows } => {
                    let write = |v: Option<f64>| cell_text(&spec.unit, v, spec.digits);
                    let markers =
                        marker_heading.is_some() && rows.iter().any(|r| r.marker.is_some());
                    let mut head = vec![first, texts(lang).charts.values.to_string()];
                    if let (true, Some(marker)) = (markers, &marker_heading) {
                        head.push(marker.clone());
                    }
                    let table_rows = rows
                        .iter()
                        .map(|row| {
                            let mut cells = vec![row.label.clone(), write(row.value)];
                            if markers {
                                cells.push(write(row.marker));
                            }
                            cells
                        })
                        .collect();
                    let table = table_of(head, table_rows);
                    (sum, ranked(&plot_label, &geom, &keys, tips, tip), table).into_any()
                }
                BarLayout::Grouped { categories, series } => {
                    let head: Vec<String> = std::iter::once(first)
                        .chain(series.iter().map(|s| s.label.clone()))
                        .collect();
                    let table_rows = categories
                        .iter()
                        .enumerate()
                        .map(|(i, category)| {
                            std::iter::once(category.clone())
                                .chain(
                                    series
                                        .iter()
                                        .map(|s| cell_text(&spec.unit, s.at(i), spec.digits)),
                                )
                                .collect()
                        })
                        .collect();
                    let table = table_of(head, table_rows);
                    (sum, grouped(&plot_label, &spec, &geom), table).into_any()
                }
            }
        }
    };

    let empty = Memo::new(move |_| geom.get().empty);
    let figure = {
        let (id, title_id) = (id.clone(), title_id.clone());
        move || {
            view! {
                <figure
                    class=own_class
                    id=id.clone()
                    tabindex=move || tipped().then_some("0")
                    aria-labelledby=title_id.clone()
                    on:pointermove=move |ev| on_tip_pointer(&ev)
                    on:pointerdown=move |ev| on_tip_pointer(&ev)
                    on:pointerleave=move |ev| on_tip_leave(&ev)
                    on:keydown=move |ev| on_tip_key(&ev)
                    on:focusin=move |ev| on_tip_focus_in(&ev)
                    on:focusout=move |ev| on_tip_focus_out(&ev)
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
                own_class,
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

/// The tip of a ranked row: its label, its value (none for a row without a value) and the app's
/// markup. The `<template data-i>` the script of the maud twin copies and this twin copies alike.
fn tip_template(
    bar: &aba_core::chart::BarItem,
    tip: Option<Callback<String, Option<AnyView>>>,
) -> impl IntoView + use<> {
    let row = (!bar.text.is_empty()).then(|| {
        view! {
            <ul class="chart-tip-rows">
                <li class=slot_class("chart-tip-row", bar.slot) data-s=bar.series.to_string()>
                    {swatch(Swatch::Box, bar.dash)}
                    <span class="chart-tip-value">{bar.text.clone()}</span>
                </li>
            </ul>
        }
    });
    let extra = tip
        .and_then(|tip| tip.run(bar.id.clone()))
        .map(|extra| view! { <div class="chart-tip-extra">{extra}</div> });
    view! {
        <template data-i=bar.group.to_string()>
            <p class="chart-tip-head">{bar.label.clone()}</p>
            {row}
            {extra}
        </template>
    }
}

fn ranked(
    plot_label: &str,
    geom: &BarGeom,
    keys: &[(Slot, String)],
    tips: bool,
    tip: Option<Callback<String, Option<AnyView>>>,
) -> impl IntoView + use<> {
    let height = coord(geom.height);
    let legend = (!keys.is_empty()).then(|| {
        let keys = keys
            .iter()
            .enumerate()
            .map(|(index, (slot, label))| {
                view! {
                    <li class=slot_class("chart-key", *slot) data-s=index.to_string()>
                        {swatch(Swatch::Box, Dash::Solid)}
                        <span class="chart-key-name">{label.clone()}</span>
                    </li>
                }
            })
            .collect_view();
        view! { <ul class="chart-legend">{keys}</ul> }
    });
    let tip_parts = tips.then(|| {
        let templates = geom
            .bars
            .iter()
            .map(|bar| tip_template(bar, tip))
            .collect_view();
        view! {
            <div class="chart-tip" aria-hidden="true" hidden></div>
            <div class="chart-live sr-only" role="status" aria-live="polite"></div>
            {templates}
        }
    });
    let names = geom
        .bars
        .iter()
        .map(|bar| {
            view! {
                <li class="chart-name" data-i=bar.group.to_string()>
                    <span class="chart-name-text">{bar.label.clone()}</span>
                    <span class="chart-name-value">{bar.text.clone()}</span>
                </li>
            }
        })
        .collect_view();
    let gridlines = geom
        .ticks
        .iter()
        .map(|tick| {
            let x = coord(tick.at);
            view! {
                <line
                    class=if tick.zero { "chart-gridline chart-zero" } else { "chart-gridline" }
                    x1=x.clone()
                    x2=x
                    y1="0"
                    y2=height.clone()
                ></line>
            }
        })
        .collect_view();
    let rows = geom
        .bars
        .iter()
        .filter(|bar| !bar.d.is_empty() || bar.marker.is_some())
        .map(|bar| {
            let path = (!bar.d.is_empty()).then(|| {
                view! {
                    <path class="chart-bar" d=bar.d.clone()>
                        <title>{bar.title.clone()}</title>
                    </path>
                }
            });
            let marker = bar.marker.zip(bar.marker_span).map(|(x, (y1, y2))| {
                view! {
                    <line
                        class="chart-marker"
                        x1=coord(x)
                        x2=coord(x)
                        y1=coord(y1)
                        y2=coord(y2)
                    ></line>
                }
            });
            view! {
                <g
                    class=slot_class("chart-series", bar.slot)
                    data-s=bar.series.to_string()
                    data-i=bar.group.to_string()
                >
                    {path}
                    {marker}
                </g>
            }
        })
        .collect_view();
    view! {
        {legend}
        <div class="chart-board">
            <ol class="chart-names">{names}</ol>
            <div class="chart-plot">
                <svg
                    class="chart-bars-plot"
                    viewBox=geom.view_box()
                    preserveAspectRatio="none"
                    width="100%"
                    height=height.clone()
                    role="img"
                    aria-labelledby=plot_label.to_string()
                >
                    {gridlines}
                    {rows}
                </svg>
                {value_labels(&geom.ticks)}
            </div>
        </div>
        {tip_parts}
    }
}

/// A group's `<title>`: its category, then each bar's value and series, in series order.
fn band_title(categories: &[String], geom: &BarGeom, index: usize) -> String {
    let mut title = categories.get(index).cloned().unwrap_or_default();
    for bar in geom
        .bars
        .iter()
        .filter(|b| b.group == index && b.value.is_some())
    {
        title.push('\n');
        title.push_str(&bar.text);
        title.push_str("  ");
        title.push_str(&bar.label);
    }
    title
}

fn grouped(plot_label: &str, spec: &BarSpec, geom: &BarGeom) -> AnyView {
    let BarLayout::Grouped { categories, series } = &spec.layout else {
        return ().into_any();
    };
    let height = coord(geom.height);
    let legend = (series.len() >= 2).then(|| {
        let keys = series
            .iter()
            .enumerate()
            .map(|(index, s)| {
                view! {
                    <li class=slot_class("chart-key", s.slot) data-s=index.to_string()>
                        {swatch(Swatch::Box, s.dash)}
                        <span class="chart-key-name">{s.label.clone()}</span>
                    </li>
                }
            })
            .collect_view();
        view! { <ul class="chart-legend">{keys}</ul> }
    });
    let y_labels = geom
        .ticks
        .iter()
        .map(|tick| {
            view! {
                <text x="46" y=coord(tick.at) dy="0.32em" text-anchor="end">{tick.text.clone()}</text>
            }
        })
        .collect_view();
    let gridlines = geom
        .ticks
        .iter()
        .map(|tick| {
            let y = coord(tick.at);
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
    let groups = geom
        .bands
        .iter()
        .map(|band| {
            let paths = geom
                .bars
                .iter()
                .filter(|b| b.group == band.index && !b.d.is_empty())
                .map(|bar| {
                    view! {
                        <path
                            class=slot_class("chart-bar", bar.slot)
                            data-s=bar.series.to_string()
                            d=bar.d.clone()
                        >
                            <title>{bar.title.clone()}</title>
                        </path>
                    }
                })
                .collect_view();
            view! {
                <g class="chart-hit" data-i=band.index.to_string()>
                    <rect
                        class="chart-band"
                        x=coord(band.start)
                        y="0"
                        width=coord(band.size())
                        height=height.clone()
                    >
                        <title>{band_title(categories, geom, band.index)}</title>
                    </rect>
                    {paths}
                </g>
            }
        })
        .collect_view();
    let category_labels = geom
        .categories
        .iter()
        .map(|label| {
            view! {
                <text
                    class=label.phone.then_some("chart-minor")
                    x=pct(label.pct)
                    y="13"
                    text-anchor=label.anchor.as_str()
                >
                    {label.text.clone()}
                </text>
            }
        })
        .collect_view();
    view! {
        {legend}
        <div class="chart-grid">
            <svg class="chart-y" width="52" height=height.clone() aria-hidden="true">{y_labels}</svg>
            <div class="chart-plot">
                <svg
                    class="chart-bars-plot"
                    viewBox=geom.view_box()
                    preserveAspectRatio="none"
                    width="100%"
                    height=height.clone()
                    role="img"
                    aria-labelledby=plot_label.to_string()
                >
                    {gridlines}
                    {groups}
                </svg>
            </div>
            <svg class="chart-x" width="100%" height="18" aria-hidden="true">{category_labels}</svg>
        </div>
    }
    .into_any()
}

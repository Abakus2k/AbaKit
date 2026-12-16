//! The Leptos chart twins (LineChart, BarChart, Sparkline, DotPair, ShareBar, HeatTiles) on
//! `aba_core::chart`; the markup is docs/charts.md, the fixtures `tests/contract/charts/`.
//!
//! | File | Widgets |
//! |---|---|
//! | `line` | [`LineChart`](line::LineChart) |
//! | `bars` | [`BarChart`](bars::BarChart) |
//! | `small` | [`Sparkline`](small::Sparkline), [`DotPair`](small::DotPair), [`ShareBar`](small::ShareBar), [`HeatTiles`](small::HeatTiles) |
//!
//! The geometry (every number, every text the chart writes itself) comes from
//! [`aba_core::chart`], which is re-exported here as [`geometry`]: an app builds a
//! [`LineSpec`](aba_core::chart::LineSpec) or a [`BarSpec`](aba_core::chart::BarSpec) with it and
//! hands it to the widget as a signal, so a new spec redraws the chart. The maud twin (aba-kit's
//! `ui` module) calls the same functions, so both write the same SVG.
//!
//! The behaviour is Rust, not a script (no `aba-chart.js` on a Leptos page): hover, tap, drag and
//! the keys (Left, Right, Home, End, Escape) show the read-out of one x in `.chart-tip`, with the
//! same rows the `<template data-i>` of that x holds; the legend's checkboxes are the line chart's
//! `visible` signal. The tooltip's place is two CSS custom properties written through CSSOM
//! (`--tip-x`: the x's place in percent of the plot's width; `--tip-y`: px from the plot's top),
//! never a `style` attribute (the CSP).

use leptos::prelude::*;

use aba_core::Lang;
use aba_core::chart::{Dash, Slot, Unit};

use crate::util::uid;
use crate::widgets::disclosure::Disclosure;

mod bars;
mod line;
mod small;

pub use bars::BarChart;
pub use line::LineChart;
pub use small::{DotPair, DotPairRow, Heat, HeatTile, HeatTiles, Part, ShareBar, Sparkline};

/// The chart geometry: specs, series, units, days (re-exported from aba-core).
pub use aba_core::chart as geometry;

/// What a cell of the Values table says where a value is missing.
pub(crate) const MISSING: &str = "\u{2013}";

/// The chart's id: the app's, else a fresh one.
pub(crate) fn chart_id(id: MaybeProp<String>) -> String {
    id.get_untracked().unwrap_or_else(|| uid("chart"))
}

/// The root's class: the chart's own classes, then the app's `class` (layout only), as a reactive
/// attribute value.
pub(crate) fn class_of(
    own: impl Into<String>,
    extra: MaybeProp<String>,
) -> impl Fn() -> String + Send + Sync + 'static {
    let own = own.into();
    move || match extra.get().as_deref().map(str::trim) {
        Some(extra) if !extra.is_empty() => format!("{own} {extra}"),
        _ => own.clone(),
    }
}

/// The `class` of an element that carries a colour slot: `own` and `s-N`.
pub(crate) fn slot_class(own: &str, slot: Slot) -> String {
    format!("{own} {}", slot.class())
}

/// The `class` of an element that carries a colour slot and a dash: `own`, `s-N` and the dash's
/// class when it has one.
pub(crate) fn slot_dash_class(own: &str, slot: Slot, dash: Dash) -> String {
    match dash.class() {
        Some(dash) => format!("{own} {} {dash}", slot.class()),
        None => format!("{own} {}", slot.class()),
    }
}

/// The shapes of a legend swatch: a short line (line charts), a box (bars, shares), a dot (dot
/// pairs). Coloured by `currentColor` from the `s-N` class around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Swatch {
    Line,
    Box,
    Dot,
}

/// A legend swatch drawn the way the series is (solid, dashed or dotted).
pub(crate) fn swatch(kind: Swatch, dash: Dash) -> AnyView {
    let base = match kind {
        Swatch::Line => "chart-swatch",
        Swatch::Box => "chart-swatch swatch-box",
        Swatch::Dot => "chart-swatch swatch-dot",
    };
    let class = match dash.class() {
        Some(dash) => format!("{base} {dash}"),
        None => base.to_string(),
    };
    match kind {
        Swatch::Line => view! {
            <svg class=class viewBox="0 0 16 8" aria-hidden="true" focusable="false">
                <line x1="0" y1="4" x2="16" y2="4"></line>
            </svg>
        }
        .into_any(),
        Swatch::Box => view! {
            <svg class=class viewBox="0 0 16 8" aria-hidden="true" focusable="false">
                <rect x="0" y="0" width="16" height="8" rx="2"></rect>
            </svg>
        }
        .into_any(),
        Swatch::Dot => view! {
            <svg class=class viewBox="0 0 16 8" aria-hidden="true" focusable="false">
                <circle cx="8" cy="4" r="4"></circle>
            </svg>
        }
        .into_any(),
    }
}

/// A number as a percentage of its box (an axis label SVG keeps its size, so its marks sit in
/// percent).
pub(crate) fn pct(value: f64) -> String {
    format!("{}%", aba_core::chart::coord(value))
}

/// The `text-anchor` of a tick label on a value axis, by where it sits (0 to 100 percent): the
/// first label starts at its mark, the last ends at it, the others are centred on it.
pub(crate) fn tick_anchor(pct: f64) -> &'static str {
    if pct <= 0.5 {
        "start"
    } else if pct >= 99.5 {
        "end"
    } else {
        "middle"
    }
}

/// A chart without a value: its caption and the "no values" sentence, no plot.
pub(crate) fn empty_figure(
    class: impl Fn() -> String + Send + Sync + 'static,
    id: String,
    title: Signal<String>,
    summary: String,
) -> impl IntoView {
    let title_id = format!("{id}-title");
    view! {
        <figure class=class id=id.clone() aria-labelledby=title_id.clone()>
            <figcaption class="chart-title" id=title_id.clone()>
                {move || title.get()}
            </figcaption>
            <p class="chart-empty">{summary}</p>
        </figure>
    }
}

/// The text of a value in the Values table: the unit's writing, or [`MISSING`].
pub(crate) fn cell_text(unit: &Unit, value: Option<f64>, digits: u8) -> String {
    match value.filter(|v| v.is_finite()) {
        Some(v) => unit.write(v, digits),
        None => MISSING.to_string(),
    }
}

/// The disclosure with every value as a table: the kit's `Disclosure` around a data table whose
/// caption (the chart's title) is for screen readers only. The first column names the row, every
/// other column is numeric.
///
/// The table is written here and not with `DataTable`, because the maud twin names its caption
/// `<chart id>-values` and `DataTable` makes its own id; a `DataTable` that takes an id would
/// replace this (Kit issues in the K3 report).
pub(crate) fn values_disclosure(
    lang: Lang,
    id: &str,
    caption: Signal<String>,
    head: Vec<String>,
    rows: Vec<Vec<String>>,
) -> impl IntoView {
    let title = aba_core::texts(lang).charts.values.to_string();
    let caption_id = format!("{id}-values");
    let head = head
        .into_iter()
        .enumerate()
        .map(|(k, text)| {
            view! { <th scope="col" class=(k > 0).then_some("num")>{text}</th> }
        })
        .collect_view();
    let body = rows
        .into_iter()
        .map(|row| {
            let cells = row
                .into_iter()
                .enumerate()
                .map(|(k, text)| view! { <td class=(k > 0).then_some("num")>{text}</td> })
                .collect_view();
            view! { <tr>{cells}</tr> }
        })
        .collect_view();
    view! {
        <Disclosure title=title class="chart-values">
            <div class="table-wrap" role="region" aria-labelledby=caption_id.clone() tabindex="0">
                <table class="table">
                    <caption id=caption_id.clone() class="sr-only">
                        {move || caption.get()}
                    </caption>
                    <thead>
                        <tr>{head}</tr>
                    </thead>
                    <tbody>{body}</tbody>
                </table>
            </div>
        </Disclosure>
    }
}

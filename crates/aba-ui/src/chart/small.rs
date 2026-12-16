//! The small charts: [`Sparkline`], [`DotPair`], [`ShareBar`] and [`HeatTiles`], the markup of
//! docs/charts.md, section 2 (Sparkline, DotPair, ShareBar, HeatTiles), the same the maud twin
//! writes. None keeps state: the values are signals and the chart follows them.

use leptos::prelude::*;

use aba_core::chart::{self, Better, Dash, Lead, Slot, Unit, coord};
use aba_core::{Lang, fill, texts};

use super::{
    Swatch, chart_id, class_of, empty_figure, listen_for_touch_outside, on_tip_focus_in,
    on_tip_focus_out, on_tip_key, on_tip_leave, on_tip_pointer, pct, slot_class, swatch,
    tick_anchor,
};
use crate::lang::use_lang;

/// The width and height of a sparkline's box as its geometry settled them (`"0 0 W H"`).
fn spark_size(view_box: &str) -> (String, String) {
    let mut parts = view_box.split_whitespace().skip(2);
    (
        parts.next().unwrap_or("64").to_string(),
        parts.next().unwrap_or("20").to_string(),
    )
}

/// A sparkline: the shape of a series in a small box, with a dot on its last value. It is hidden
/// from assistive technology (`aria-hidden`): put the value as text beside it.
///
/// ```ignore
/// <Sparkline values=Signal::derive(move || last_30_days.get()) />
/// ```
#[component]
pub fn Sparkline(
    /// The values, oldest first; `None` is a gap (the line spans it).
    #[prop(into)]
    values: Signal<Vec<Option<f64>>>,
    /// The box's width in px.
    #[prop(default = 64.0)]
    width: f64,
    /// The box's height in px.
    #[prop(default = 20.0)]
    height: f64,
) -> impl IntoView {
    move || {
        let geom = chart::spark(&values.get(), width, height);
        let (w, h) = spark_size(&geom.view_box);
        let path = (!geom.d.is_empty())
            .then(|| view! { <path class="spark-line" d=geom.d.clone()></path> });
        let dot = geom.last.map(|(x, y)| {
            view! { <line class="spark-dot" x1=coord(x) x2=coord(x) y1=coord(y) y2=coord(y)></line> }
        });
        view! {
            <svg
                class="spark"
                viewBox=geom.view_box.clone()
                preserveAspectRatio="none"
                width=w
                height=h
                aria-hidden="true"
                focusable="false"
            >
                {path}
                {dot}
            </svg>
        }
    }
}

/// One row of a [`DotPair`]: its label and its two values (`None` where one is missing).
#[derive(Debug, Clone, PartialEq)]
pub struct DotPairRow {
    pub label: String,
    pub a: Option<f64>,
    pub b: Option<f64>,
}

impl DotPairRow {
    pub fn new(label: impl Into<String>, a: Option<f64>, b: Option<f64>) -> DotPairRow {
        DotPairRow {
            label: label.into(),
            a,
            b,
        }
    }
}

/// "LABEL: A_NAME A_TEXT, B_NAME B_TEXT", leaving out a value the row does not have.
fn row_label(label: &str, a: &str, b: &str, row: &chart::DotRow) -> String {
    let parts: Vec<String> = [(a, &row.a_text), (b, &row.b_text)]
        .into_iter()
        .filter(|(_, text)| !text.is_empty())
        .map(|(name, text)| format!("{name} {text}"))
        .collect();
    format!("{label}: {}", parts.join(", "))
}

/// "A_NAME ahead by DELTA", "even", or nothing where the row has no lead.
fn lead_text(lang: Lang, a: &str, b: &str, row: &chart::DotRow) -> Option<String> {
    let t = texts(lang).charts;
    match row.lead? {
        Lead::First => Some(fill(t.ahead_by, &[("name", a), ("delta", &row.delta_text)])),
        Lead::Second => Some(fill(t.ahead_by, &[("name", b), ("delta", &row.delta_text)])),
        Lead::Even => Some(t.even.to_string()),
    }
}

/// A row's classes: `dot-row`, and with a lead its `lead-first`, `lead-second` or `lead-even`.
fn row_class(lead: Option<Better>, row: &chart::DotRow) -> &'static str {
    match (lead, row.lead) {
        (Some(_), Some(Lead::First)) => "dot-row lead-first",
        (Some(_), Some(Lead::Second)) => "dot-row lead-second",
        (Some(_), Some(Lead::Even)) => "dot-row lead-even",
        _ => "dot-row",
    }
}

/// The last row of a dot pair's tip: who is ahead (a line swatch in the leader's colour) and by
/// how much; "even" alone for two values that are the same.
fn lead_row(
    lang: Lang,
    a: &str,
    b: &str,
    lead: Lead,
    row: &chart::DotRow,
) -> impl IntoView + use<> {
    let t = texts(lang).charts;
    let (class, name) = match lead {
        Lead::First => ("lead-first", fill(t.ahead, &[("name", a)])),
        Lead::Second => ("lead-second", fill(t.ahead, &[("name", b)])),
        Lead::Even => ("lead-even", t.even.to_string()),
    };
    let marked = lead != Lead::Even;
    view! {
        <li class=format!("chart-tip-row lead-row {class}")>
            {marked.then(|| swatch(Swatch::Line, Dash::Solid))}
            <span class="chart-tip-name">{name}</span>
            {marked.then(|| view! { <span class="chart-tip-value">{row.delta_text.clone()}</span> })}
        </li>
    }
}

/// The tip of a dot pair's row: its label, its two values, who leads and the app's markup (the
/// `<template data-i>` the script of the maud twin copies and this twin copies alike).
#[allow(clippy::too_many_arguments)]
fn dot_template(
    index: usize,
    lang: Lang,
    label: &str,
    (a, b): (&str, &str),
    row: &chart::DotRow,
    lead: Option<Better>,
    extra: Option<AnyView>,
) -> impl IntoView + use<> {
    let value = |text: &str, class: &'static str, data_s: &'static str, name: &str| {
        (!text.is_empty()).then(|| {
            view! {
                <li class=format!("chart-tip-row {class}") data-s=data_s>
                    {swatch(Swatch::Dot, Dash::Solid)}
                    <span class="chart-tip-name">{name.to_string()}</span>
                    <span class="chart-tip-value">{text.to_string()}</span>
                </li>
            }
        })
    };
    let first = value(&row.a_text, "s-1", "0", a);
    let second = value(&row.b_text, "s-2", "1", b);
    let ahead = lead
        .and(row.lead)
        .map(|lead| lead_row(lang, a, b, lead, row));
    view! {
        <template data-i=index.to_string()>
            <p class="chart-tip-head">{label.to_string()}</p>
            <ul class="chart-tip-rows">{first}{second}{ahead}</ul>
            {extra.map(|extra| view! { <div class="chart-tip-extra">{extra}</div> })}
        </template>
    }
}

/// Two dots per row on one shared scale, joined by a line (a duel: this against that): slot 1 for
/// the first value, slot 2 for the second. Positions are percent of the track, so a dot stays
/// round on any width; each track names both values in its `aria-label`.
///
/// `lead` colours each row's link by who is ahead (the second value is ahead when it is higher
/// ([`Better::Higher`]) or lower ([`Better::Lower`]) than the first), says so in the row's
/// `aria-label` and adds two legend keys. `tips` (or `row_tip`) turns on the tips: hovering,
/// tapping or focusing a row shows its two values, who leads and the app's markup; the focused
/// chart takes Up, Down, Home, End and Escape (docs/charts.md, "Tips and lead colours").
///
/// ```ignore
/// <DotPair lang=Lang::English title="Against last month" a_name="This month" b_name="Last month" rows=rows />
/// ```
#[component]
pub fn DotPair(
    #[prop(into)] title: Signal<String>,
    /// The first dot's name (slot 1) and the second's (slot 2), in the legend.
    #[prop(into)]
    a_name: Signal<String>,
    #[prop(into)] b_name: Signal<String>,
    #[prop(into)] rows: Signal<Vec<DotPairRow>>,
    /// The language of "No values yet." (the chart's only built-in text); the provided language when not set.
    #[prop(optional, into)]
    lang: MaybeProp<Lang>,
    /// The scale's ends; without them the scale holds every value and zero.
    #[prop(optional)]
    domain: Option<(f64, f64)>,
    /// How a value is written on the axis and in a label (plain numbers by default).
    #[prop(optional)]
    unit: Unit,
    /// Decimals of a row's value text.
    #[prop(default = 1)]
    digits: u8,
    /// Which way is better, to colour each row's link by who is ahead: the second value is ahead
    /// when it is higher (`Better::Higher`) or lower (`Better::Lower`) than the first.
    #[prop(optional)]
    lead: Option<Better>,
    /// Tips on the rows (their two values and who leads).
    #[prop(optional)]
    tips: bool,
    /// The app's markup in a row's tip: called with the row's index, `None` for a row without
    /// extra. Turns the tips on.
    #[prop(optional)]
    row_tip: Option<Callback<usize, Option<AnyView>>>,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = chart_id(id);
    let ctx_lang = use_lang();
    let title_id = format!("{id}-title");
    let tips = tips || row_tip.is_some();
    if tips {
        listen_for_touch_outside(id.clone());
    }
    let has_value = move |rows: &[DotPairRow]| {
        rows.iter()
            .any(|r| r.a.is_some_and(f64::is_finite) || r.b.is_some_and(f64::is_finite))
    };
    let empty = Memo::new(move |_| !has_value(&rows.get()));
    let body = move || {
        let rows = rows.get();
        let pairs: Vec<(Option<f64>, Option<f64>)> = rows.iter().map(|r| (r.a, r.b)).collect();
        let geom = chart::dot_pair_by(&pairs, domain, &unit, digits, lead.unwrap_or_default());
        let (a_name, b_name) = (a_name.get(), b_name.get());
        let lang_now = lang.get().unwrap_or_else(|| ctx_lang.get());
        let items = rows
            .iter()
            .zip(&geom.rows)
            .enumerate()
            .map(|(index, (row, dots))| {
                let zero = geom.zero.map(|z| {
                    view! { <line class="dot-zero" x1=pct(z) x2=pct(z) y1="0" y2="22"></line> }
                });
                let link = dots.link.map(|(lo, hi)| {
                    view! { <line class="dot-link" x1=pct(lo) x2=pct(hi) y1="11" y2="11"></line> }
                });
                let a = dots
                    .a
                    .map(|at| view! { <circle class="dot s-1" cx=pct(at) cy="11" r="6"></circle> });
                let b = dots
                    .b
                    .map(|at| view! { <circle class="dot s-2" cx=pct(at) cy="11" r="6"></circle> });
                let mut name = row_label(&row.label, &a_name, &b_name, dots);
                if lead.is_some()
                    && let Some(ahead) = lead_text(lang_now, &a_name, &b_name, dots)
                {
                    name.push_str(", ");
                    name.push_str(&ahead);
                }
                view! {
                    <li class=row_class(lead, dots) data-i=tips.then(|| index.to_string())>
                        <span class="dot-label">{row.label.clone()}</span>
                        <svg
                            class="dot-track"
                            width="100%"
                            height="22"
                            role="img"
                            aria-label=name
                        >
                            {zero}
                            {link}
                            {a}
                            {b}
                        </svg>
                    </li>
                }
            })
            .collect_view();
        let ticks = geom
            .ticks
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
        let t = texts(lang_now).charts;
        let lead_keys = lead.is_some().then(|| {
            view! {
                <li class="chart-key lead-key lead-second">
                    {swatch(Swatch::Line, Dash::Solid)}
                    <span class="chart-key-name">{fill(t.ahead, &[("name", &b_name)])}</span>
                </li>
                <li class="chart-key lead-key lead-first">
                    {swatch(Swatch::Line, Dash::Solid)}
                    <span class="chart-key-name">{fill(t.ahead, &[("name", &a_name)])}</span>
                </li>
            }
        });
        let tip_parts = tips.then(|| {
            let templates = rows
                .iter()
                .zip(&geom.rows)
                .enumerate()
                .map(|(index, (row, dots))| {
                    let extra = row_tip.and_then(|tip| tip.run(index));
                    dot_template(
                        index,
                        lang_now,
                        &row.label,
                        (&a_name, &b_name),
                        dots,
                        lead,
                        extra,
                    )
                })
                .collect_view();
            view! {
                <div class="chart-tip" aria-hidden="true" hidden></div>
                <div class="chart-live sr-only" role="status" aria-live="polite"></div>
                {templates}
            }
        });
        view! {
            <ul class="chart-legend">
                <li class="chart-key s-1" data-s="0">
                    {swatch(Swatch::Dot, Dash::Solid)}
                    <span class="chart-key-name">{a_name.clone()}</span>
                </li>
                <li class="chart-key s-2" data-s="1">
                    {swatch(Swatch::Dot, Dash::Solid)}
                    <span class="chart-key-name">{b_name.clone()}</span>
                </li>
                {lead_keys}
            </ul>
            <ul class="dot-rows">{items}</ul>
            <svg class="chart-x" width="100%" height="18" aria-hidden="true">{ticks}</svg>
            {tip_parts}
        }
    };
    let own = move || {
        let base = if tips {
            "chart dot-pair has-tips"
        } else {
            "chart dot-pair"
        };
        class_of(base, class)()
    };
    let figure = {
        let (id, title_id) = (id.clone(), title_id.clone());
        move || {
            view! {
                <figure
                    class=own
                    id=id.clone()
                    tabindex=tips.then_some("0")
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
                own,
                id.clone(),
                title,
                texts(lang.get().unwrap_or_else(|| ctx_lang.get()))
                    .charts
                    .no_values
                    .to_string(),
            )
            .into_any()
        } else {
            figure().into_any()
        }
    }
}

/// One part of a [`ShareBar`]: its label, its value (what the share is made of) and its colour.
/// A value at or below zero, or not finite, has no segment.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub label: String,
    pub value: f64,
    pub slot: Slot,
}

impl Part {
    pub fn new(label: impl Into<String>, value: f64, slot: Slot) -> Part {
        Part {
            label: label.into(),
            value,
            slot,
        }
    }
}

/// One 100 % stacked bar with a legend that names every part and its value (instead of a donut).
/// The 2 px gaps between segments are the stylesheet's.
///
/// ```ignore
/// <ShareBar lang=Lang::English title="Where it went" parts=parts digits=0 />
/// ```
#[component]
pub fn ShareBar(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] parts: Signal<Vec<Part>>,
    /// The language of "No values yet." (the chart's only built-in text); the provided language when not set.
    #[prop(optional, into)]
    lang: MaybeProp<Lang>,
    /// How a part's value is written in the legend and the `<title>`.
    #[prop(optional)]
    unit: Unit,
    /// Decimals of a part's value text.
    #[prop(default = 1)]
    digits: u8,
    #[prop(optional, into)] id: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = chart_id(id);
    let ctx_lang = use_lang();
    let title_id = format!("{id}-title");
    let segments = move |parts: &[Part]| {
        let values: Vec<f64> = parts.iter().map(|p| p.value).collect();
        chart::share(&values)
    };
    let empty = Memo::new(move |_| segments(&parts.get()).is_empty());
    let body = {
        let (title_id, sum_id) = (title_id.clone(), format!("{id}-sum"));
        move || {
            let parts = parts.get();
            let segs = segments(&parts);
            // (segment, part, value text), in order
            let shown: Vec<_> = segs
                .iter()
                .map(|seg| {
                    let part = &parts[seg.index];
                    (seg, part, unit.write(part.value, digits))
                })
                .collect();
            let summary = shown
                .iter()
                .map(|(_, part, text)| format!("{} {text}", part.label))
                .collect::<Vec<_>>()
                .join(", ");
            let rects = shown
                .iter()
                .map(|(seg, part, text)| {
                    view! {
                        <rect
                            class=slot_class("share-seg", part.slot)
                            data-s=seg.index.to_string()
                            x=pct(seg.x_pct)
                            y="0"
                            width=pct(seg.w_pct)
                            height="16"
                        >
                            <title>{format!("{}: {text}", part.label)}</title>
                        </rect>
                    }
                })
                .collect_view();
            let keys = shown
                .iter()
                .map(|(seg, part, text)| {
                    view! {
                        <li class=slot_class("chart-key", part.slot) data-s=seg.index.to_string()>
                            {swatch(Swatch::Box, Dash::Solid)}
                            <span class="chart-key-name">{part.label.clone()}</span>
                            <span class="chart-key-value">{text.clone()}</span>
                        </li>
                    }
                })
                .collect_view();
            view! {
                <svg
                    class="share"
                    width="100%"
                    height="16"
                    role="img"
                    aria-labelledby=format!("{title_id} {sum_id}")
                >
                    {rects}
                </svg>
                <p class="sr-only" id=sum_id.clone()>{summary}</p>
                <ul class="chart-legend">{keys}</ul>
            }
        }
    };
    let own = move || class_of("chart share-bar", class)();
    let figure = {
        let (id, title_id) = (id.clone(), title_id.clone());
        move || {
            view! {
                <figure class=own id=id.clone() aria-labelledby=title_id.clone()>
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
                own,
                id.clone(),
                title,
                texts(lang.get().unwrap_or_else(|| ctx_lang.get()))
                    .charts
                    .no_values
                    .to_string(),
            )
            .into_any()
        } else {
            figure().into_any()
        }
    }
}

/// What the colour of a heat tile says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Heat {
    /// Up or down (`chart::heat_step`, -3 to 3): the danger side, a grey middle, the ok side. The
    /// tile's text keeps the sign.
    #[default]
    Signed,
    /// How much (`chart::heat_level`, 0 to 4): one hue in five steps.
    Level,
}

/// One tile of [`HeatTiles`]: its label, its value as text (with its sign: the value is never
/// colour alone), its step (`-3..=3` signed, `0..=4` level; anything else is held to the range;
/// `aba_ui::geometry::heat_step` and `heat_level` give it) and its link (a tile without one is
/// not a link).
#[derive(Debug, Clone, PartialEq)]
pub struct HeatTile {
    pub label: String,
    pub text: String,
    pub step: i8,
    pub href: Option<String>,
}

impl HeatTile {
    pub fn new(label: impl Into<String>, text: impl Into<String>, step: i8) -> HeatTile {
        HeatTile {
            label: label.into(),
            text: text.into(),
            step,
            href: None,
        }
    }

    /// The tile links to `href`.
    pub fn href(mut self, href: impl Into<String>) -> HeatTile {
        self.href = Some(href.into());
        self
    }
}

/// The class of a tile's step: `step-m3` to `step-p3` (signed), `level-0` to `level-4` (level).
pub(crate) fn step_class(mode: Heat, step: i8) -> String {
    match mode {
        Heat::Signed => match step.clamp(-3, 3) {
            0 => "step-0".to_string(),
            n if n < 0 => format!("step-m{}", -n),
            n => format!("step-p{n}"),
        },
        Heat::Level => format!("level-{}", step.clamp(0, 4)),
    }
}

/// A grid of tiles, each coloured by a step. The value is always text in the tile.
///
/// `tile_tip` gives tiles a tip: called with a tile's index, it returns the app's markup for that
/// tile's tip (`None` for a tile without a tip). Hovering or focusing such a tile shows its label,
/// its value and the markup (a tap on a tile that is a link follows the link); the list is then
/// wrapped in a focusable `div.heat-wrap` (`role="group"`, named by `label` or a built-in text)
/// that takes the arrow keys, Home, End and Escape (docs/charts.md, "Tips and lead colours").
///
/// ```ignore
/// <HeatTiles mode=Heat::Level tiles=tiles />
/// ```
#[component]
pub fn HeatTiles(
    #[prop(into)] tiles: Signal<Vec<HeatTile>>,
    #[prop(optional)] mode: Heat,
    /// The app's markup in a tile's tip, by the tile's index.
    #[prop(optional)]
    tile_tip: Option<Callback<usize, Option<AnyView>>>,
    /// The id of the wrapper of a list with tips; else one is made.
    #[prop(optional, into)]
    id: MaybeProp<String>,
    /// The name of the wrapper of a list with tips (a group a screen reader announces); a built-in
    /// text that says the arrow keys move between the tiles when not set.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// The language of that built-in name; the provided language when not set.
    #[prop(optional, into)]
    lang: MaybeProp<Lang>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let ctx_lang = use_lang();
    let base = match mode {
        Heat::Signed => "heat-tiles signed",
        Heat::Level => "heat-tiles level",
    };
    let id = chart_id(id);
    if tile_tip.is_some() {
        let id = id.clone();
        listen_for_touch_outside(id);
    }
    move || {
        let group_name = label.get().unwrap_or_else(|| {
            let lang_now = lang.get().unwrap_or_else(|| ctx_lang.get());
            texts(lang_now).charts.tiles_keys.to_string()
        });
        // (index, tile, its tip), in order
        let shown: Vec<(usize, HeatTile, Option<AnyView>)> = tiles
            .get()
            .into_iter()
            .enumerate()
            .map(|(index, tile)| {
                let tip = tile_tip.and_then(|tip| tip.run(index));
                (index, tile, tip)
            })
            .collect();
        let any_tip = shown.iter().any(|(_, _, tip)| tip.is_some());
        let mut items = Vec::new();
        let mut templates = Vec::new();
        for (index, tile, tip) in shown {
            let (label, text) = (tile.label.clone(), tile.text.clone());
            let inside = view! {
                <span class="heat-label">{tile.label}</span>
                <span class="heat-value">{tile.text}</span>
            };
            let link = match tile.href {
                Some(href) => view! { <a href=href>{inside}</a> }.into_any(),
                None => view! { <span>{inside}</span> }.into_any(),
            };
            items.push(view! {
                <li
                    class=format!("heat-tile {}", step_class(mode, tile.step))
                    data-i=tip.is_some().then(|| index.to_string())
                >
                    {link}
                </li>
            });
            if let Some(tip) = tip {
                templates.push(view! {
                    <template data-i=index.to_string()>
                        <p class="chart-tip-head">{label}</p>
                        <ul class="chart-tip-rows">
                            <li class="chart-tip-row">
                                <span class="chart-tip-value">{text}</span>
                            </li>
                        </ul>
                        <div class="chart-tip-extra">{tip}</div>
                    </template>
                });
            }
        }
        let list = view! { <ul class=class_of(base, class)>{items}</ul> };
        if any_tip {
            view! {
                <div
                    class="heat-wrap has-tips"
                    id=id.clone()
                    tabindex="0"
                    role="group"
                    aria-label=group_name
                    on:pointermove=move |ev| on_tip_pointer(&ev)
                    on:pointerdown=move |ev| on_tip_pointer(&ev)
                    on:pointerleave=move |ev| on_tip_leave(&ev)
                    on:keydown=move |ev| on_tip_key(&ev)
                    on:focusin=move |ev| on_tip_focus_in(&ev)
                    on:focusout=move |ev| on_tip_focus_out(&ev)
                >
                    {list}
                    <div class="chart-tip" aria-hidden="true" hidden></div>
                    <div class="chart-live sr-only" role="status" aria-live="polite"></div>
                    {templates}
                </div>
            }
            .into_any()
        } else {
            list.into_any()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_is_a_class_held_to_its_range() {
        assert_eq!(step_class(Heat::Signed, -3), "step-m3");
        assert_eq!(step_class(Heat::Signed, -1), "step-m1");
        assert_eq!(step_class(Heat::Signed, 0), "step-0");
        assert_eq!(step_class(Heat::Signed, 2), "step-p2");
        assert_eq!(step_class(Heat::Signed, 9), "step-p3");
        assert_eq!(step_class(Heat::Signed, -9), "step-m3");
        assert_eq!(step_class(Heat::Level, 0), "level-0");
        assert_eq!(step_class(Heat::Level, 4), "level-4");
        assert_eq!(step_class(Heat::Level, 7), "level-4");
        assert_eq!(step_class(Heat::Level, -2), "level-0");
    }

    #[test]
    fn the_spark_box_is_what_the_geometry_settled() {
        let geom = chart::spark(&[Some(1.0), Some(2.0)], 80.0, 24.0);
        assert_eq!(spark_size(&geom.view_box), ("80".into(), "24".into()));
        let geom = chart::spark(&[], f64::NAN, -1.0);
        assert_eq!(spark_size(&geom.view_box), ("64".into(), "20".into()));
    }

    #[test]
    fn a_dot_pair_row_names_the_values_it_has() {
        let both = chart::DotRow {
            a: Some(10.0),
            b: Some(20.0),
            link: None,
            a_text: "2.0".into(),
            b_text: "-1.0".into(),
            lead: None,
            delta_text: String::new(),
        };
        assert_eq!(
            row_label("Alpha", "Mine", "Theirs", &both),
            "Alpha: Mine 2.0, Theirs -1.0"
        );
        let one = chart::DotRow {
            b: None,
            b_text: String::new(),
            ..both
        };
        assert_eq!(row_label("Beta", "Mine", "Theirs", &one), "Beta: Mine 2.0");
    }
}

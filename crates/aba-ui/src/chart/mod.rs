//! The Leptos chart twins (LineChart, BarChart, Sparkline, DotPair, ShareBar, HeatTiles) on
//! `aba_core::chart`; the markup is docs/charts.md, the fixtures `tests/contract/charts/`.
//!
//! | File | Widgets |
//! |---|---|
//! | `line` | [`LineChart`](line::LineChart) |
//! | `live` | [`LiveChart`](live::LiveChart): grows while it is shown (0.10.0) |
//! | `cursor` | [`ChartCursor`](cursor::ChartCursor), [`ChartZoomBar`](cursor::ChartZoomBar): one cursor and one zoom for several live charts (0.10.0) |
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
use aba_core::chart::{Slot, Unit};

/// How a line is drawn: solid, dashed or dotted (also `LiveSeries::dash`).
pub use aba_core::chart::Dash;

use crate::util::uid;
use crate::widgets::disclosure::Disclosure;

mod bars;
mod cursor;
mod line;
mod live;
mod small;

pub use bars::BarChart;
pub use cursor::{ChartCursor, ChartZoomBar};
pub use line::LineChart;
pub use live::{LiveChart, LiveLimit, LiveMark, LiveSeries};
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
/// replace this.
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

// ---- Tips on the dot pair, the ranked bars and the heat tiles ------------------------------------
//
// The same behaviour `aba-chart.js` gives the maud twin, in Rust: a pointer over or a tap on a hit
// element (`[data-i]`), the focus in one, or a key on the focused host (the figure, or the heat
// tiles' wrapper, both `.has-tips`) copies that hit's `<template data-i>` into the host's
// `.chart-tip` and places it. The place is two CSS custom properties written through CSSOM
// (`--tip-x`, `--tip-y`: px from the host's padding box), never a `style` attribute (the CSP).
// The state is the DOM itself: the hit elements with the class `on` and the tip's `hidden`.

use std::cell::RefCell;

use leptos::ev;
use wasm_bindgen::JsCast;
use web_sys::Element;

/// The margin between a tip and the viewport's edge, px.
const TIP_MARGIN: f64 = 8.0;

/// How a tip was opened: a mouse puts it away on leaving, a touch on the next touch elsewhere, a
/// key or the focus when the focus leaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Opened {
    Mouse,
    Touch,
    Key,
}

thread_local! {
    /// The host whose tip is open, and how it was opened (one at a time).
    static OPEN: RefCell<Option<(Element, Opened)>> = const { RefCell::new(None) };
}

/// A box in viewport px.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Area {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

/// Where a tip of `tip` (width, height) goes, in viewport px (left, top): centred on the pointer
/// (`pointer_x`) or on the middle of the `anchor` for a key, above the anchor where there is
/// room and else below it, held inside `viewport` (width, height) with a margin of 8 px.
pub(crate) fn place_tip(
    anchor: Area,
    tip: (f64, f64),
    pointer_x: Option<f64>,
    viewport: (f64, f64),
) -> (f64, f64) {
    let (w, h) = tip;
    let centre = pointer_x.unwrap_or(anchor.left + anchor.width / 2.0);
    let right_most = (viewport.0 - TIP_MARGIN - w).max(TIP_MARGIN);
    let left = (centre - w / 2.0).min(right_most).max(TIP_MARGIN);
    let mut top = anchor.top - h;
    if top < TIP_MARGIN {
        let below = anchor.top + anchor.height;
        top = if below + h <= viewport.1 - TIP_MARGIN {
            below
        } else {
            top.max(TIP_MARGIN)
        };
    }
    (left, top)
}

/// What a key does to a tip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TipKey {
    Show(usize),
    Hide,
}

/// The key's effect on a host whose shown index is `current`, given the indexes that have a tip
/// (`order`, as they stand): Down steps on (and Right, in a grid of tiles), Up steps back (and
/// Left), Home and End jump, Escape hides; any other key is none. They stop at the ends; with
/// nothing shown a step on starts at the first and a step back at the last.
pub(crate) fn tip_key(
    key: &str,
    current: Option<usize>,
    order: &[usize],
    grid: bool,
) -> Option<TipKey> {
    let stepped = match key {
        "ArrowDown" => "ArrowRight",
        "ArrowUp" => "ArrowLeft",
        "ArrowRight" | "ArrowLeft" if !grid => return None,
        other => other,
    };
    match line::key_move(stepped, current, order)? {
        line::Move::Show(i) => Some(TipKey::Show(i)),
        line::Move::Hide => Some(TipKey::Hide),
    }
}

fn is_hit(el: &Element) -> bool {
    el.has_attribute("data-i") && !el.tag_name().eq_ignore_ascii_case("template")
}

/// The index of a hit element.
fn hit_index(el: &Element) -> Option<usize> {
    el.get_attribute("data-i")?.parse().ok()
}

/// The `.has-tips` host of an event's target.
fn host_of(target: Option<web_sys::EventTarget>) -> Option<(Element, Element)> {
    let target = target?.dyn_into::<Element>().ok()?;
    let host = target.closest(".has-tips").ok()??;
    Some((host, target))
}

/// The hit element at or above `target`, inside `host`.
fn hit_at(host: &Element, target: &Element) -> Option<Element> {
    let hit = target.closest("[data-i]").ok()??;
    (is_hit(&hit) && host.contains(Some(&hit))).then_some(hit)
}

fn elements(host: &Element, selector: &str) -> Vec<Element> {
    let Ok(list) = host.query_selector_all(selector) else {
        return Vec::new();
    };
    (0..list.length())
        .filter_map(|k| list.item(k)?.dyn_into::<Element>().ok())
        .collect()
}

/// The indexes that have a tip (a `<template data-i>` each), as they stand.
fn tip_order(host: &Element) -> Vec<usize> {
    elements(host, "template[data-i]")
        .iter()
        .filter_map(hit_index)
        .collect()
}

/// The index whose tip shows (its hit elements carry `on`).
fn tip_current(host: &Element) -> Option<usize> {
    elements(host, "[data-i].on")
        .iter()
        .filter(|el| is_hit(el))
        .find_map(hit_index)
}

fn tip_box(host: &Element) -> Option<web_sys::HtmlElement> {
    host.query_selector(":scope > .chart-tip")
        .ok()
        .flatten()
        .and_then(|el| el.dyn_into().ok())
}

fn set_live(host: &Element, text: &str) {
    if let Ok(Some(live)) = host.query_selector(":scope > .chart-live") {
        live.set_text_content(Some(text));
    }
}

fn text_of(el: &Element) -> String {
    el.text_content()
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// What the live region says for the open tip: the head, then each row (name and value), then the
/// app's extra markup.
fn spoken(tip: &web_sys::HtmlElement) -> String {
    let mut parts = Vec::new();
    if let Ok(Some(head)) = tip.query_selector(".chart-tip-head") {
        parts.push(text_of(&head));
    }
    for row in elements(tip, ".chart-tip-row") {
        let part = |class: &str| {
            row.query_selector(class)
                .ok()
                .flatten()
                .map(|el| text_of(&el))
                .unwrap_or_default()
        };
        parts.push(
            format!("{} {}", part(".chart-tip-name"), part(".chart-tip-value"))
                .trim()
                .to_string(),
        );
    }
    if let Ok(Some(extra)) = tip.query_selector(".chart-tip-extra") {
        parts.push(text_of(&extra));
    }
    parts.retain(|p| !p.is_empty());
    parts.join(", ")
}

fn rect_of(el: &Element) -> Area {
    let r = el.get_bounding_client_rect();
    Area {
        left: r.left(),
        top: r.top(),
        width: r.width(),
        height: r.height(),
    }
}

fn forget(host: &Element) {
    OPEN.with(|open| {
        let mut open = open.borrow_mut();
        if open.as_ref().is_some_and(|(h, _)| h == host) {
            *open = None;
        }
    });
}

/// Puts the tip of `host` away.
pub(crate) fn tip_hide(host: &Element) {
    for el in elements(host, "[data-i].on") {
        let _ = el.class_list().remove_1("on");
    }
    if let Some(tip) = tip_box(host) {
        tip.set_hidden(true);
        tip.set_text_content(None);
    }
    set_live(host, "");
    forget(host);
}

/// Shows the tip of index `i`: its template copied into the box, its hit elements marked `on`, the
/// box placed. `pointer_x` is the pointer's x (none for a key or the focus); `speak` writes the
/// live region.
fn tip_show(host: &Element, i: usize, pointer_x: Option<f64>, opened: Opened, speak: bool) {
    let selector = format!("[data-i=\"{i}\"]");
    let hits: Vec<Element> = elements(host, &selector)
        .into_iter()
        .filter(is_hit)
        .collect();
    let template = elements(host, &format!("template{selector}"))
        .into_iter()
        .next();
    let (Some(first), Some(template), Some(tip)) = (hits.first(), template, tip_box(host)) else {
        return;
    };
    let other = OPEN.with(|open| open.borrow().as_ref().map(|(h, _)| h.clone()));
    if let Some(other) = other.filter(|h| h != host) {
        tip_hide(&other);
    }
    for el in elements(host, "[data-i].on") {
        let _ = el.class_list().remove_1("on");
    }
    for hit in &hits {
        let _ = hit.class_list().add_1("on");
    }
    if opened == Opened::Key {
        let options = web_sys::ScrollIntoViewOptions::new();
        options.set_block(web_sys::ScrollLogicalPosition::Nearest);
        first.scroll_into_view_with_scroll_into_view_options(&options);
    }
    // The template's rows: its `content` (a document fragment) where the browser parsed the
    // markup, its own children where this twin built it with the DOM.
    let own: web_sys::Node = template.clone().into();
    let source = js_sys::Reflect::get(&template, &"content".into())
        .ok()
        .and_then(|c| c.dyn_into::<web_sys::Node>().ok())
        .filter(web_sys::Node::has_child_nodes)
        .unwrap_or(own);
    tip.set_text_content(None);
    let children = source.child_nodes();
    for k in 0..children.length() {
        if let Some(copy) = children
            .item(k)
            .and_then(|child| child.clone_node_with_deep(true).ok())
        {
            let _ = tip.append_child(&copy);
        }
    }
    tip.set_hidden(false);
    let viewport = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
        .map(|root| {
            (
                f64::from(root.client_width()),
                f64::from(root.client_height()),
            )
        })
        .unwrap_or((320.0, 480.0));
    let (left, top) = place_tip(
        rect_of(first),
        (
            f64::from(tip.offset_width()),
            f64::from(tip.offset_height()),
        ),
        pointer_x,
        viewport,
    );
    let frame = rect_of(host);
    let style = tip.style();
    let _ = style.set_property(
        "--tip-x",
        &format!(
            "{}px",
            (left - frame.left - f64::from(host.client_left())).round()
        ),
    );
    let _ = style.set_property(
        "--tip-y",
        &format!(
            "{}px",
            (top - frame.top - f64::from(host.client_top())).round()
        ),
    );
    OPEN.with(|open| *open.borrow_mut() = Some((host.clone(), opened)));
    if speak {
        set_live(host, &spoken(&tip));
    }
}

/// A pointer moved or went down on a host (`pointermove`, `pointerdown`).
pub(crate) fn on_tip_pointer(ev: &ev::PointerEvent) {
    let Some((host, target)) = host_of(ev.target()) else {
        return;
    };
    let mouse = ev.pointer_type() == "mouse";
    let opened = if mouse { Opened::Mouse } else { Opened::Touch };
    if ev.type_() == "pointermove" && !mouse && ev.buttons() == 0 {
        return;
    }
    // the tip stays while the pointer is on it
    if target
        .closest(".chart-tip")
        .ok()
        .flatten()
        .is_some_and(|tip| host.contains(Some(&tip)))
    {
        return;
    }
    let Some(hit) = hit_at(&host, &target) else {
        if mouse || ev.type_() == "pointerdown" {
            tip_hide(&host);
        }
        return;
    };
    // a tap on a tile that is a link follows the link
    if !mouse && hit.query_selector("a[href]").ok().flatten().is_some() {
        return;
    }
    let Some(i) = hit_index(&hit) else {
        return;
    };
    let open = OPEN.with(|open| open.borrow().as_ref().map(|(h, o)| (h.clone(), *o)));
    if tip_current(&host) == Some(i) && open == Some((host.clone(), opened)) {
        return;
    }
    tip_show(&host, i, Some(f64::from(ev.client_x())), opened, !mouse);
}

/// A mouse left a host: its tip goes (a finger leaves when it lifts, and its tip stays).
pub(crate) fn on_tip_leave(ev: &ev::PointerEvent) {
    if ev.pointer_type() != "mouse" {
        return;
    }
    if let Some((host, _)) = host_of(ev.target()) {
        tip_hide(&host);
    }
}

/// A key on a host: the arrows, Home and End on the focused host itself, Escape anywhere in it.
pub(crate) fn on_tip_key(ev: &ev::KeyboardEvent) {
    if ev.ctrl_key() || ev.alt_key() || ev.meta_key() {
        return;
    }
    let Some((host, target)) = host_of(ev.target()) else {
        return;
    };
    let current = tip_current(&host);
    if ev.key() == "Escape" {
        if current.is_some() {
            ev.prevent_default();
            tip_hide(&host);
        }
        return;
    }
    if target != host {
        return;
    }
    let grid = host.class_list().contains("heat-wrap");
    if let Some(TipKey::Show(i)) = tip_key(&ev.key(), current, &tip_order(&host), grid) {
        ev.prevent_default();
        tip_show(&host, i, None, Opened::Key, true);
    }
}

/// The focus went into a tile of a host: its tip shows while it has the focus.
pub(crate) fn on_tip_focus_in(ev: &ev::FocusEvent) {
    let Some((host, target)) = host_of(ev.target()) else {
        return;
    };
    if target == host {
        return;
    }
    if let Some(i) = hit_at(&host, &target).as_ref().and_then(hit_index) {
        tip_show(&host, i, None, Opened::Key, true);
    }
}

/// The focus left a host (to somewhere outside it, and no pointer on it): its tip goes.
pub(crate) fn on_tip_focus_out(ev: &ev::FocusEvent) {
    let Some((host, _)) = host_of(ev.target()) else {
        return;
    };
    let to = ev
        .related_target()
        .and_then(|t| t.dyn_into::<Element>().ok());
    if to.is_some_and(|to| host.contains(Some(&to))) {
        return;
    }
    if host.matches(":hover").unwrap_or(false) {
        return;
    }
    tip_hide(&host);
}

/// A touch that lands outside the host `id` puts its tip away (a window listener, as the script
/// does for the maud twin; the host render has no window). The listener goes when the chart's
/// owner is cleaned up, so a chart mounted again and again leaves nothing behind; call it only for
/// a chart that has tips.
pub(crate) fn listen_for_touch_outside(id: String) {
    #[cfg(target_arch = "wasm32")]
    {
        let handle = window_event_listener(ev::pointerdown, move |ev| tip_touch_outside(&id, &ev));
        let held = StoredValue::new_local(Some(handle));
        on_cleanup(move || {
            if let Some(handle) = held.try_update_value(Option::take).flatten() {
                handle.remove();
            }
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = id;
}

#[cfg(target_arch = "wasm32")]
fn tip_touch_outside(id: &str, ev: &ev::PointerEvent) {
    let Some(host) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id(id))
    else {
        return;
    };
    let touch_open = OPEN.with(|open| {
        open.borrow()
            .as_ref()
            .is_some_and(|(h, o)| *h == host && *o == Opened::Touch)
    });
    let outside = ev
        .target()
        .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
        .is_none_or(|t| !host.contains(Some(&t)));
    if touch_open && outside {
        tip_hide(&host);
    }
}

#[cfg(test)]
mod tip_tests {
    use super::*;

    fn area(left: f64, top: f64, width: f64, height: f64) -> Area {
        Area {
            left,
            top,
            width,
            height,
        }
    }

    #[test]
    fn a_tip_goes_above_the_box_and_stays_inside_the_viewport() {
        let vp = (320.0, 480.0);
        // room above: touching the box's top, centred on the pointer
        let (x, y) = place_tip(
            area(20.0, 200.0, 280.0, 24.0),
            (100.0, 60.0),
            Some(160.0),
            vp,
        );
        assert_eq!((x, y), (110.0, 140.0));
        // a key centres on the box
        let (x, _) = place_tip(area(20.0, 200.0, 280.0, 24.0), (100.0, 60.0), None, vp);
        assert_eq!(x, 110.0);
        // the left edge keeps 8 px
        let (x, _) = place_tip(area(0.0, 200.0, 40.0, 24.0), (100.0, 60.0), Some(5.0), vp);
        assert_eq!(x, 8.0);
        // the right edge keeps 8 px
        let (x, _) = place_tip(
            area(0.0, 200.0, 320.0, 24.0),
            (100.0, 60.0),
            Some(315.0),
            vp,
        );
        assert_eq!(x, 212.0);
        // a tip wider than the viewport starts at the margin
        let (x, _) = place_tip(
            area(0.0, 200.0, 320.0, 24.0),
            (400.0, 60.0),
            Some(160.0),
            vp,
        );
        assert_eq!(x, 8.0);
    }

    #[test]
    fn a_tip_flips_below_where_there_is_no_room_above() {
        let vp = (320.0, 480.0);
        let (_, y) = place_tip(area(20.0, 30.0, 100.0, 24.0), (100.0, 60.0), None, vp);
        assert_eq!(y, 54.0, "below the box");
        // neither fits: held at the top margin
        let (_, y) = place_tip(area(20.0, 30.0, 100.0, 24.0), (100.0, 440.0), None, vp);
        assert_eq!(y, 8.0);
    }

    #[test]
    fn the_keys_step_vertically_and_in_a_grid_sideways_too() {
        let order = [0, 2, 3];
        assert_eq!(
            tip_key("ArrowDown", None, &order, false),
            Some(TipKey::Show(0))
        );
        assert_eq!(
            tip_key("ArrowUp", None, &order, false),
            Some(TipKey::Show(3))
        );
        assert_eq!(
            tip_key("ArrowDown", Some(0), &order, false),
            Some(TipKey::Show(2))
        );
        assert_eq!(
            tip_key("ArrowUp", Some(0), &order, false),
            Some(TipKey::Show(0)),
            "stops"
        );
        assert_eq!(tip_key("ArrowRight", Some(0), &order, false), None);
        assert_eq!(
            tip_key("ArrowRight", Some(0), &order, true),
            Some(TipKey::Show(2))
        );
        assert_eq!(
            tip_key("ArrowLeft", Some(3), &order, true),
            Some(TipKey::Show(2))
        );
        assert_eq!(
            tip_key("End", Some(0), &order, false),
            Some(TipKey::Show(3))
        );
        assert_eq!(
            tip_key("Home", Some(3), &order, false),
            Some(TipKey::Show(0))
        );
        assert_eq!(
            tip_key("Escape", Some(3), &order, false),
            Some(TipKey::Hide)
        );
        assert_eq!(tip_key("Enter", Some(3), &order, false), None);
    }
}

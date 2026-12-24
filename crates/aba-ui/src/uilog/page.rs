//! What the usage log reads from the page: where something is, of which kind it is, and what lay
//! where a press hit nothing. The answers are numbers, flags and words of `aba_core::uilog`; no text
//! of the page leaves this file.
//!
//! These functions read something that could hold a text, each to decide one thing (a test in
//! `mod.rs` keeps such reads inside them):
//!
//! | Function | Reads | Gives |
//! |---|---|---|
//! | [`mark_of`] | `data-ui` | a name that `ui_name!` checked, by its check |
//! | [`icon_of`] | the drawing of an icon | which icon of the kit it is |
//! | [`slider_tenth`] | the number of a slider and its limits | its tenth, 1 to 10 |
//! | [`page_of`] | the address and the navigation's addresses | a route pattern or an entry's number |
//! | [`build_of`] | the file name of the app's program | the first eight hex digits of its hash |
//! | [`loaded_how`], [`fault_of`] | the browser's own words for a load and an error's type | an enum |

use std::sync::OnceLock;

use aba_core::uilog::{
    BLOCKS, Block, EditKind, FaultKind, Input, KINDS, Kind, LAYS, Lay, LayerKind, Load, Mode,
    Place, Route, SIDE_FROM, UiRoutes, VARIANTS, Variant, Word, ZONES, Zone,
};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element, HtmlInputElement, NodeList, Window};

use crate::icon::Icon;
use crate::sheet::{Step, swipe_step};
use crate::shell::{NavLink, nav_active};
use crate::widgets::pictures::picture_swipe;

/// The log is over for this page: something it needs is missing or broke, or it was switched off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Over;

/// What a look at the page gives.
pub(super) type Look<T> = Result<T, Over>;

impl From<JsValue> for Over {
    fn from(_: JsValue) -> Over {
        Over
    }
}

/// Nothing is recorded for an event that starts in one of these.
const QUIET: &str = ".ui-quiet, input[type=password], input[autocomplete$=password]";
/// Where a person types.
const FIELDS: &str = "textarea, [contenteditable]:not([contenteditable=false]), \
    input:not([type=checkbox], [type=radio], [type=range], [type=button], [type=submit], [type=reset], \
    [type=image], [type=file], [type=color], [type=hidden])";
/// The highest number a place has.
const MOST: u32 = 99;

pub(super) fn window() -> Look<Window> {
    web_sys::window().ok_or(Over)
}

pub(super) fn document() -> Look<Document> {
    window()?.document().ok_or(Over)
}

/// The element an event happened at; the document has none.
pub(super) fn target_of(ev: &web_sys::Event) -> Option<Element> {
    ev.target().and_then(|t| t.dyn_into::<Element>().ok())
}

// ---- the tables as selectors --------------------------------------------------------------------

/// So many lines of a table are asked for at once: the browser is asked a dozen times for the word
/// of an element and not once per line.
const AT_ONCE: usize = 7;

/// The selectors of one of `aba_core::uilog`'s tables. The words stay in the table; a line's number
/// leads to them, so that this is in the program once.
struct Table {
    lines: Vec<&'static str>,
    /// All of them, for `closest`.
    all: String,
    groups: Vec<String>,
}

impl Table {
    fn new(lines: Vec<&'static str>) -> Table {
        Table {
            all: lines.join(", "),
            groups: lines.chunks(AT_ONCE).map(|some| some.join(", ")).collect(),
            lines,
        }
    }

    /// The first line that matches `el`.
    fn line_of(&self, el: &Element) -> Look<Option<usize>> {
        for (at, group) in self.groups.iter().enumerate() {
            if !el.matches(group)? {
                continue;
            }
            let from = at * AT_ONCE;
            for (at, line) in self.lines.iter().enumerate().skip(from).take(AT_ONCE) {
                if el.matches(line)? {
                    return Ok(Some(at));
                }
            }
        }
        Ok(None)
    }

    /// The elements whose first line is one that `is` says yes to, and that match none of `never`.
    /// One `:is(..):not(..)` for all such lines that stand together: the browser tries the rare
    /// part only where the first one fits.
    fn elements(&self, is: &dyn Fn(usize) -> bool, never: &[String]) -> String {
        let mut all = String::new();
        let mut before: Vec<&str> = never.iter().map(String::as_str).collect();
        let mut at = 0;
        while at < self.lines.len() {
            let from = at;
            while at < self.lines.len() && is(at) {
                at += 1;
            }
            if at == from {
                before.push(self.lines[at]);
                at += 1;
                continue;
            }
            if !all.is_empty() {
                all.push_str(", ");
            }
            all.push_str(":is(");
            all.push_str(&self.lines[from..at].join(", "));
            all.push(')');
            if !before.is_empty() {
                all.push_str(":not(");
                all.push_str(&before.join(", "));
                all.push(')');
            }
        }
        all
    }
}

/// The tables, ready for the browser.
struct Selectors {
    zones: Table,
    blocks: Table,
    kinds: Table,
    variants: Table,
    lays: Table,
    layers: Table,
    /// The labels that are a control together with the input in them.
    labels: String,
    /// Per word of a block or a control: what counts as one, in the main part and inside a zone.
    counted: Vec<(&'static str, String, String)>,
}

impl Selectors {
    fn new() -> Selectors {
        let zones = Table::new(ZONES.iter().map(|line| line.0).collect());
        let blocks = Table::new(BLOCKS.iter().map(|line| line.0).collect());
        let kinds = Table::new(KINDS.iter().map(|line| line.0).collect());
        let mut labels = String::from("label.chip");
        for label in kinds.lines.iter().filter(|line| line.starts_with("label.")) {
            labels.push_str(", ");
            labels.push_str(label);
        }
        // An input inside such a label is the same control as the label.
        let never = [
            format!(":is({labels}) input"),
            zones.all.clone(),
            format!(":is({}) *", zones.all),
        ];
        let mut counted = Vec::new();
        for block in Block::ALL {
            let is = |at: usize| BLOCKS[at].1 == *block;
            let main = blocks.elements(&is, &never[1..]);
            counted.push((block.word(), main, blocks.elements(&is, &[])));
        }
        for kind in Kind::ALL {
            let is = |at: usize| KINDS[at].1 == *kind;
            let main = kinds.elements(&is, &never);
            counted.push((kind.word(), main, kinds.elements(&is, &never[..1])));
        }
        Selectors {
            zones,
            blocks,
            kinds,
            variants: Table::new(VARIANTS.iter().map(|line| line.0).collect()),
            lays: Table::new(LAYS.iter().map(|line| line.0).collect()),
            layers: Table::new(LAYERS.iter().map(|line| line.0).collect()),
            labels,
            counted,
        }
    }

    fn counted(&self, word: &str, in_main: bool) -> Look<&str> {
        let line = self
            .counted
            .iter()
            .find(|line| line.0 == word)
            .ok_or(Over)?;
        Ok(if in_main { &line.1 } else { &line.2 })
    }
}

fn selectors() -> &'static Selectors {
    static ALL: OnceLock<Selectors> = OnceLock::new();
    ALL.get_or_init(Selectors::new)
}

/// The word of a table's line.
fn word_at<W: Copy>(table: &[(&'static str, W)], line: Option<usize>) -> Option<W> {
    line.and_then(|line| table.get(line)).map(|line| line.1)
}

// ---- where --------------------------------------------------------------------------------------

/// Where an element is, down to its block.
pub(super) struct Spot {
    pub(super) zone: Zone,
    /// The element of the zone; `None` for the main part.
    root: Option<Element>,
    block: Option<Element>,
    /// The zone and the block.
    pub(super) place: Place,
}

/// The zone around `el` and its element.
fn zone_of(el: &Element) -> Look<(Zone, Option<Element>)> {
    let zones = &selectors().zones.all;
    let mut from = Some(el.clone());
    while let Some(near) = from {
        let Some(root) = near.closest(zones)? else {
            break;
        };
        let zone = word_at(ZONES, selectors().zones.line_of(&root)?).ok_or(Over)?;
        // Inside a sheet its head is a part of it.
        if zone == Zone::Head && root.closest("dialog.sheet")?.is_some() {
            from = root.parent_element();
            continue;
        }
        let zone = if zone == Zone::Bar && size()?[0] >= SIDE_FROM {
            Zone::Side
        } else {
            zone
        };
        return Ok((zone, Some(root)));
    }
    Ok((Zone::Main, None))
}

/// Which of the page's `list` `el` is, from 1; 1 when it is not among them.
fn position_in(
    list: &NodeList,
    el: &Element,
    counts: impl Fn(&Element) -> Look<bool>,
) -> Look<u32> {
    let mut before = 0;
    for at in 0..list.length() {
        let Some(one) = list.get(at) else {
            break;
        };
        if el.is_same_node(Some(&one)) {
            return Ok(before + 1);
        }
        if counts(one.unchecked_ref())? {
            before += 1;
            if before >= MOST {
                return Ok(MOST);
            }
        }
    }
    Ok(1)
}

/// The number of a zone: which of the elements that match the same selector it is.
fn zone_number(zone: Zone, root: &Element) -> Look<u32> {
    if !zone.is_numbered() {
        return Ok(0);
    }
    let selector = ZONES.iter().find(|row| row.1 == zone).ok_or(Over)?.0;
    let all = document()?.query_selector_all(selector)?;
    position_in(&all, root, |_| Ok(true))
}

/// The number of `el` among the elements of the same word in `inside` (`None`: in the page).
fn number_of(
    el: &Element,
    word: &str,
    root: Option<&Element>,
    inside: Option<&Element>,
) -> Look<u32> {
    let selector = selectors().counted(word, root.is_none())?;
    let all = match inside.or(root) {
        Some(inside) => inside.query_selector_all(selector)?,
        None => document()?.query_selector_all(selector)?,
    };
    // In the main part the selector leaves the other zones out by itself.
    position_in(&all, el, |one| {
        Ok(match root {
            None => true,
            Some(root) => zone_of(one)?.1.as_ref() == Some(root),
        })
    })
}

/// Where `el` is.
pub(super) fn spot(el: &Element) -> Look<Spot> {
    let (zone, root) = zone_of(el)?;
    let mut place = match &root {
        Some(root) => Place::zone(zone, zone_number(zone, root)?),
        None => Place::zone(zone, 0),
    };
    let near = el.closest(&selectors().blocks.all)?;
    let block = near.filter(|near| root.as_ref().is_none_or(|root| root.contains(Some(near))));
    if let Some(near) = &block {
        let word = word_at(BLOCKS, selectors().blocks.line_of(near)?).ok_or(Over)?;
        place = place.block(word, number_of(near, word.word(), root.as_ref(), None)?);
    }
    Ok(Spot {
        zone,
        root,
        block,
        place,
    })
}

// ---- what ---------------------------------------------------------------------------------------

/// Whether nothing may be recorded for what starts at `el`.
pub(super) fn is_quiet(el: &Element) -> Look<bool> {
    Ok(el.closest(QUIET)?.is_some())
}

/// Whether a person types at `el`.
pub(super) fn is_field(el: &Element) -> Look<bool> {
    Ok(el.closest(FIELDS)?.is_some())
}

/// Whether the focus is where a person types.
pub(super) fn types_now() -> Look<bool> {
    match document()?.active_element() {
        Some(el) => is_field(&el),
        None => Ok(false),
    }
}

/// The pressable around `el`: a label that is a control with its input, else the nearest control.
pub(super) fn control_at(el: &Element) -> Look<Option<Element>> {
    let all = selectors();
    let Some(near) = el.closest(&all.kinds.all)? else {
        return Ok(None);
    };
    if near.has_type::<HtmlInputElement>()
        && let Some(label) = near.closest(&all.labels)?
    {
        return Ok(Some(label));
    }
    Ok(Some(near))
}

/// The kind of a control and its place.
pub(super) fn control(el: &Element, spot: &Spot) -> Look<(Kind, Place)> {
    let kind = word_at(KINDS, selectors().kinds.line_of(el)?).ok_or(Over)?;
    let number = number_of(el, kind.word(), spot.root.as_ref(), spot.block.as_ref())?;
    Ok((kind, spot.place.control(kind, number)))
}

/// What lay at `el`, where a press hit nothing.
pub(super) fn lay(el: &Element, spot: &Spot) -> Look<Lay> {
    let near = el.closest(&selectors().lays.all)?.filter(|near| {
        spot.root
            .as_ref()
            .is_none_or(|root| root.contains(Some(near)))
    });
    match near {
        Some(near) => Ok(word_at(LAYS, selectors().lays.line_of(&near)?).unwrap_or(Lay::Empty)),
        None => Ok(Lay::Empty),
    }
}

/// The variant of a button; other kinds have none.
pub(super) fn variant(el: &Element, kind: Kind) -> Look<Option<Variant>> {
    match kind {
        Kind::Button | Kind::IconButton | Kind::Hold => {
            Ok(word_at(VARIANTS, selectors().variants.line_of(el)?))
        }
        _ => Ok(None),
    }
}

/// Whether the control takes no press now, also when it is a label of an input that is off.
pub(super) fn takes_no_press(el: &Element) -> Look<bool> {
    Ok(el.matches(":disabled, [aria-disabled='true'], label:has(input:disabled)")?)
}

/// The name a developer gave the element with `ui_name!`.
pub(super) fn mark_of(el: &Element) -> Option<Word> {
    Word::from_mark(&el.get_attribute("data-ui")?)
}

/// The kit's icon in a control.
pub(super) fn icon_of(el: &Element) -> Look<Option<Icon>> {
    let Some(sign) = el.query_selector("svg.icon")? else {
        return Ok(None);
    };
    let lines = sign.query_selector_all("path")?;
    let lines: Vec<String> = (0..lines.length())
        .filter_map(|at| {
            lines
                .get(at)?
                .dyn_into::<Element>()
                .ok()?
                .get_attribute("d")
        })
        .collect();
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    Ok(Icon::from_paths(&lines))
}

/// How many screens below the top of its page or sheet the height `y` of the window is, which is
/// `high`.
pub(super) fn deep(el: &Element, spot: &Spot, y: f64, high: f64) -> Look<f64> {
    Ok(match spot.zone {
        Zone::Sheet => match el.closest(".sheet-body")? {
            Some(body) => {
                let top = y - body.get_bounding_client_rect().top();
                let view = f64::from(body.client_height()).max(1.0);
                (f64::from(body.scroll_top()) + top) / view
            }
            None => y / high,
        },
        Zone::Main | Zone::Head => {
            let page = document()?.scrolling_element();
            let page = page.map_or(0, |page| page.scroll_top());
            // A page one screen high scrolls in its main element.
            let main = el.closest("main")?.map_or(0, |main| main.scroll_top());
            (f64::from(page) + f64::from(main) + y) / high
        }
        _ => y / high,
    })
}

/// The middle of an element in the window.
pub(super) fn middle(el: &Element) -> (f64, f64) {
    let area = el.get_bounding_client_rect();
    (
        area.left() + area.width() / 2.0,
        area.top() + area.height() / 2.0,
    )
}

/// Whether the person has marked text: the click that ends that is no press.
pub(super) fn has_selection() -> Look<bool> {
    let marked = window()?.get_selection()?;
    Ok(marked.is_some_and(|marked| !marked.is_collapsed()))
}

// ---- what a control says ------------------------------------------------------------------------

/// The kind of a field that is typed into or picked in.
pub(super) fn edit_kind(kind: Kind) -> Option<EditKind> {
    match kind {
        Kind::Text => Some(EditKind::Text),
        Kind::Number => Some(EditKind::Number),
        Kind::Date => Some(EditKind::Date),
        Kind::File => Some(EditKind::File),
        _ => None,
    }
}

/// The position of a choice, a switch or a slider that was just changed, and out of how many.
pub(super) fn position(el: &Element) -> Look<(Option<u32>, Option<u32>)> {
    if let Some(list) = el.dyn_ref::<web_sys::HtmlSelectElement>() {
        let at = u32::try_from(list.selected_index() + 1).unwrap_or(0);
        return Ok((Some(at), Some(list.length())));
    }
    let Some(input) = el.dyn_ref::<HtmlInputElement>() else {
        return Ok((None, None));
    };
    if el.matches("[type=radio]")? {
        let group = el.closest("fieldset, [role=radiogroup]")?;
        let Some(group) = group.or_else(|| el.parent_element()) else {
            return Ok((None, None));
        };
        let all = group.query_selector_all("input[type=radio]")?;
        return Ok((
            Some(position_in(&all, el, |_| Ok(true))?),
            Some(all.length()),
        ));
    }
    if el.matches("[type=range]")? {
        return Ok((slider_tenth(input), Some(10)));
    }
    if el.matches("[type=checkbox]")? {
        return Ok((Some(1 + u32::from(input.checked())), Some(2)));
    }
    Ok((None, None))
}

/// In which tenth of its way a slider stands, 1 to 10.
fn slider_tenth(slider: &HtmlInputElement) -> Option<u32> {
    let at = slider.value_as_number();
    let limit = |text: String, else_: f64| text.parse().unwrap_or(else_);
    tenth(at, limit(slider.min(), 0.0), limit(slider.max(), 100.0))
}

fn tenth(at: f64, low: f64, high: f64) -> Option<u32> {
    let part = (at - low) / (high - low);
    part.is_finite()
        .then(|| (part * 10.0).floor().clamp(0.0, 9.0) as u32 + 1)
}

/// The arrow button whose step the kit runs for a sideways swipe that began at `from`; `None` when
/// that is no swipe of the kit.
pub(super) fn swiped(
    from: &Element,
    (dx, dy): (f64, f64),
    ms: f64,
    mouse: bool,
) -> Look<Option<Element>> {
    let nth = |bar: Option<Element>, selector: &str, step: Step| -> Look<Option<Element>> {
        let Some(bar) = bar else {
            return Ok(None);
        };
        let arrow = bar
            .query_selector_all(selector)?
            .get(u32::from(step == Step::Next));
        Ok(arrow.and_then(|arrow| arrow.dyn_into().ok()))
    };
    if let Some(picture) = from.closest(".photos-open, .photos-stage:not(.zoomed)")? {
        let Some(step) = picture_swipe(dx, dy, ms) else {
            return Ok(None);
        };
        let bar = match picture.closest("dialog.photos-full")? {
            Some(full) => Some(full),
            None => picture.parent_element(),
        };
        return nth(bar, ".photos-bar .icon-btn", step);
    }
    if mouse {
        return Ok(None);
    }
    if let Some(body) = from.closest(".sheet-paged .sheet-body")? {
        let own = from.closest(crate::sheet::OWN_ARROWS)?.is_some();
        return match swipe_step(dx, dy, ms).filter(|_| !own) {
            Some(step) => nth(body.closest(".sheet")?, ".sheet-pager button", step),
            None => Ok(None),
        };
    }
    if let Some(toast) = from.closest(".toast")?
        && crate::toast::rules::dismisses(dx, dy)
    {
        return Ok(toast.query_selector(".icon-btn")?);
    }
    Ok(None)
}

// ---- layers -------------------------------------------------------------------------------------

const LAYERS: &[(&str, LayerKind)] = &[
    ("dialog.sheet", LayerKind::Sheet),
    ("dialog.photos-full", LayerKind::Viewer),
    (".menu-list", LayerKind::Menu),
    ("details.nav-more-menu", LayerKind::More),
    ("details:not(.menu)", LayerKind::Fold),
];

/// What kind of layer an element is that opens and closes; `None` for one the log does not know.
pub(super) fn layer_kind(el: &Element) -> Look<Option<LayerKind>> {
    Ok(word_at(LAYERS, selectors().layers.line_of(el)?))
}

/// Whether the layer is open now.
pub(super) fn is_open(el: &Element, kind: LayerKind) -> bool {
    match kind {
        LayerKind::Menu => !el.has_attribute("hidden"),
        _ => el.has_attribute("open"),
    }
}

/// The place of a layer.
pub(super) fn layer_place(el: &Element, kind: LayerKind) -> Look<Place> {
    let numbered = |zone| Ok(Place::zone(zone, zone_number(zone, el)?));
    match kind {
        LayerKind::Sheet => numbered(Zone::Sheet),
        LayerKind::Viewer => numbered(Zone::Viewer),
        LayerKind::Menu => numbered(Zone::Menu),
        LayerKind::More => Ok(Place::zone(Zone::More, 0)),
        // The nearest block of a fold is the fold itself.
        LayerKind::Fold => Ok(spot(el)?.place),
    }
}

/// Whether a press on `el` asks the layer around it to close: the close button of a sheet or of the
/// full-screen pictures, or what opened an open menu or More list.
pub(super) fn is_close_button(el: &Element) -> Look<bool> {
    if el
        .matches(".sheet-head > .icon-btn, .photos-close, details.nav-more-menu[open] > summary")?
    {
        return Ok(true);
    }
    let Some(frame) = el.closest(".menu")? else {
        return Ok(false);
    };
    Ok(frame.query_selector(".menu-list:not([hidden])")?.is_some()
        && el.closest(".menu-list")?.is_none())
}

// ---- the window ---------------------------------------------------------------------------------

/// The window, width and height.
pub(super) fn size() -> Look<[u32; 2]> {
    let window = window()?;
    let side = |side: JsValue| side.as_f64().map(|px| px.max(1.0) as u32).ok_or(Over);
    Ok([side(window.inner_width()?)?, side(window.inner_height()?)?])
}

/// Whether the browser answers yes to a media query.
fn media(query: &str) -> Look<bool> {
    Ok(window()?.match_media(query)?.is_some_and(|m| m.matches()))
}

pub(super) fn input() -> Look<Input> {
    Ok(if media("(pointer: coarse)")? {
        Input::Touch
    } else {
        Input::Mouse
    })
}

pub(super) fn mode() -> Look<Mode> {
    let own = media(
        "(display-mode: standalone), (display-mode: fullscreen), (display-mode: minimal-ui)",
    )?;
    Ok(if own { Mode::App } else { Mode::Tab })
}

/// The entries of the browser's own timing list of one type, with one text field of each.
fn timings(kind: &str, field: &str) -> Vec<String> {
    let Some(clock) = web_sys::window().and_then(|w| w.performance()) else {
        return Vec::new();
    };
    clock
        .get_entries_by_type(kind)
        .iter()
        .filter_map(|entry| {
            js_sys::Reflect::get(&entry, &field.into())
                .ok()?
                .as_string()
        })
        .collect()
}

pub(super) fn loaded_how() -> Load {
    match timings("navigation", "type").first() {
        Some(how) if how == "reload" => Load::Reload,
        _ => Load::Cold,
    }
}

/// The app's build: the first eight hex digits of the hash in the file name of its program.
pub(super) fn build_of() -> Option<u32> {
    timings("resource", "name")
        .iter()
        .find_map(|address| hash_of(address))
}

fn hash_of(address: &str) -> Option<u32> {
    let file = address.split(['?', '#']).next()?.rsplit('/').next()?;
    let stem = file.strip_suffix(".wasm")?;
    let hash = stem.rsplit(['-', '_', '.']).find(|part| {
        part.len() >= 8 && part.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    })?;
    u32::from_str_radix(&hash[..8], 16).ok()
}

/// What broke, by the type of the event and of its error; `None` for a notice without an error (a
/// resize that took two rounds, a script of another origin).
pub(super) fn fault_of(ev: &web_sys::Event) -> Option<FaultKind> {
    if target_of(ev).is_some() {
        return Some(FaultKind::File);
    }
    let error = ["error", "reason"]
        .iter()
        .find_map(|field| js_sys::Reflect::get(ev, &(*field).into()).ok())
        .filter(|error| !error.is_null() && !error.is_undefined());
    let Some(error) = error else {
        // A refused promise may carry nothing.
        return (ev.type_() == "unhandledrejection").then_some(FaultKind::Script);
    };
    // A panic ends in the trap of a WebAssembly program.
    let kind = js_sys::Reflect::get(&error, &"name".into()).ok();
    let trap = kind.and_then(|kind| kind.as_string()).as_deref() == Some("RuntimeError");
    Some(if trap {
        FaultKind::Panic
    } else {
        FaultKind::Script
    })
}

/// The page at `path`: its pattern, or without patterns the number of its navigation entry.
pub(super) fn page_of(routes: Option<UiRoutes>, path: &str, nav: &[NavLink]) -> Route {
    if let Some(routes) = routes {
        return routes.find(path).unwrap_or(Route::unnamed(0, false));
    }
    let path = path.split(['?', '#']).next().unwrap_or_default();
    // The entry with the longest address that leads here, else one the page is below by its own word.
    let mut best: Option<(usize, usize, bool)> = None;
    for (at, link) in nav.iter().enumerate() {
        let own = link.href.split(['?', '#']).next().unwrap_or_default();
        let near = std::iter::once(own)
            .chain(link.under.iter().map(String::as_str))
            .filter(|address| nav_active(address, path))
            .map(str::len)
            .max();
        if let Some(near) = near
            && best.is_none_or(|(_, most, _)| near > most)
        {
            best = Some((at + 1, near, path != own));
        }
    }
    match best {
        Some((entry, _, below)) => Route::unnamed(u8::try_from(entry).unwrap_or(u8::MAX), below),
        None => Route::unnamed(0, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_its_pattern_or_the_number_of_its_entry() {
        const ROUTES: UiRoutes = UiRoutes::new(&["/", "/recipes/:id"]);
        let nav = [
            NavLink::new("/", "Week"),
            NavLink::new("/recipes", "Recipes").current_under("/cook"),
            NavLink::new("/recipes/new", "New"),
        ];
        let named = |path| page_of(Some(ROUTES), path, &nav).as_str().to_string();
        assert_eq!(named("/"), "/");
        assert_eq!(named("/recipes/tomato-soup"), "/recipes/:");
        assert_eq!(named("/elsewhere"), "nav0", "no pattern fits");
        let plain = |path| page_of(None, path, &nav).as_str().to_string();
        assert_eq!(plain("/"), "nav1");
        assert_eq!(plain("/recipes"), "nav2");
        assert_eq!(plain("/recipes/tomato-soup"), "nav2/:");
        assert_eq!(plain("/recipes/new?from=soup"), "nav3");
        assert_eq!(plain("/cook/7"), "nav2/:");
        assert_eq!(plain("/secret"), "nav0");
    }

    #[test]
    fn a_build_is_the_hash_of_the_program_and_nothing_else() {
        let hash = |address| hash_of(address).map(|b| format!("{b:08x}"));
        assert_eq!(
            hash("http://host/app-9f31c2aa77e1f0b2_bg.wasm").as_deref(),
            Some("9f31c2aa")
        );
        assert_eq!(
            hash("/pkg/app-0a1b2c3d.wasm?v=2").as_deref(),
            Some("0a1b2c3d")
        );
        assert_eq!(hash("http://host/app_bg.wasm"), None);
        assert_eq!(hash("http://host/app-9f31c2aa77e1f0b2.js"), None);
        assert_eq!(hash("http://host/deadbeefcafe/app.wasm"), None);
    }

    #[test]
    fn a_slider_gives_its_tenth() {
        assert_eq!(tenth(0.0, 0.0, 100.0), Some(1));
        assert_eq!(tenth(9.9, 0.0, 100.0), Some(1));
        assert_eq!(tenth(10.0, 0.0, 100.0), Some(2));
        assert_eq!(tenth(100.0, 0.0, 100.0), Some(10));
        assert_eq!(tenth(-5.0, -5.0, 5.0), Some(1));
        assert_eq!(tenth(1.0, 1.0, 1.0), None);
    }

    #[test]
    fn a_word_is_counted_without_what_an_earlier_line_of_the_table_takes() {
        let all = selectors();
        let buttons = all.counted("button", false).unwrap_or_default();
        let (own, not) = buttons.split_once(":not(").unwrap_or_default();
        assert!(own.contains("button") && !own.contains("chip"), "{own}");
        assert!(
            not.contains(".icon-btn") && not.contains("input[type=file]"),
            "{not}"
        );
        assert!(
            !not.contains("nav.nav"),
            "another zone counts only from the main part"
        );
        assert!(
            all.counted("button", true)
                .is_ok_and(|s| s.contains(":is(dialog.sheet, "))
        );
        let table = Table::new(vec![".a", ".b", ".c"]);
        assert_eq!(table.elements(&|at| at == 0, &[]), ":is(.a)");
        assert_eq!(table.elements(&|at| at > 0, &[]), ":is(.b, .c):not(.a)");
        assert_eq!(
            table.elements(&|at| at != 1, &[]),
            ":is(.a), :is(.c):not(.b)"
        );
        assert!(all.counted("no-word", true).is_err());
    }
}

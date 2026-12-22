//! The maud data widgets (Stat and Stats, FilterBar, MonthStepper, RangePresets, DayGroups and
//! the compact [`Density`]); the fixtures are `tests/contract/data/`, the markup and the class
//! names are fixed in docs/charts.md ("Data widgets").
//!
//! | Twin | Markup | aba-ui twin |
//! |---|---|---|
//! | [`Stat`], [`Stats`] | `div.stats > div.stat` (label, value, delta, note, spark) | `Stat`, `Stats` |
//! | [`FilterBar`] | `div.filter-bar[.sticky]` (a group of chips and links, one row) | `FilterBar` |
//! | [`MonthStepper`] | `nav.month-stepper`: two links and the month as text | `MonthStepper` (links) |
//! | [`range_presets`] | `nav.chips.range-presets > a.chip` | `RangePresets` (on `Segmented`) |
//! | [`DayGroups`] | `div.day-groups > div.day-group > h3 + ul` | `DayGroupList` (0.6.0, its own file) |
//! | [`Density`] | `data-density="compact"` on `<html>` (`Shell::density`) | `AppFrame density` |
//!
//! A Stat's delta, note and spark are slots: the app passes rendered markup (`delta(..)`,
//! `sparkline(..)`, a text). Nothing here writes a style attribute or a script; the sticky bar
//! and the compact density are CSS (`57-data.css`, `20-shell.css`).
//!
//! 0.11.0: [`Stat::href`] makes the whole tile a link (`a.stat`; `data/stat-link`), and
//! [`ColorKey`] is a key of swatches and their texts outside a chart (`ul.color-key`;
//! `widgets/color-key`), the twin of aba-ui's `ColorKey`.

// The type a day group and a month are made from (an app need not depend on aba-core for it).
pub use aba_core::chart::Day;
// What a colour key's entry is made from (an app need not depend on aba-core for it).
use aba_core::chart::{day_label_long, month_short};
pub use aba_core::key::{KeyColor, KeyEntry, KeyMark};
use aba_core::{Icon, Lang, texts};
use maud::{Markup, Render, html};

use super::icon::icon;
use super::util::class_list;

// ---- density ---------------------------------------------------------------------------------

/// How much a page shows per screen. `Compact` is for the data apps (a table of 40 rows, six
/// tiles in a row): the base text 14 px, a table row 33 px, a chip 32 px and a narrower side
/// navigation; every target stays 44 px under `(pointer: coarse)`. It is written as
/// `data-density="compact"` on `<html>` ([`Shell::density`](crate::theme::Shell::density)); the
/// comfortable density writes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Density {
    /// The kit's own spacing (the default).
    #[default]
    Comfortable,
    /// The data apps' spacing.
    Compact,
}

impl Density {
    /// The value of the `data-density` attribute, `None` for the comfortable density (no
    /// attribute at all).
    pub fn attribute(self) -> Option<&'static str> {
        match self {
            Density::Comfortable => None,
            Density::Compact => Some("compact"),
        }
    }
}

// ---- Stat and Stats --------------------------------------------------------------------------

/// One figure with its name: a tile of a [`Stats`] row. The label and the value are texts; the
/// delta (`ui::delta(..)`), the note and the spark (`ui::sparkline(..)`, which is `aria-hidden`:
/// the value is the text) are optional slots that take any markup.
///
/// ```
/// use aba_kit::ui::Stat;
///
/// let tile = Stat::new("Balance", "1,204.50").note("since Monday");
/// let html = maud::Render::render(&tile).into_string();
/// assert!(html.contains(r#"<p class="stat-value">1,204.50</p>"#));
/// ```
#[derive(Debug, Clone)]
pub struct Stat {
    label: Markup,
    value: Markup,
    delta: Option<Markup>,
    note: Option<Markup>,
    spark: Option<Markup>,
    class: Option<String>,
    href: Option<String>,
}

impl Stat {
    pub fn new(label: impl Render, value: impl Render) -> Stat {
        Stat {
            label: label.render(),
            value: value.render(),
            delta: None,
            note: None,
            spark: None,
            class: None,
            href: None,
        }
    }

    /// The whole tile is a link to `href` (`a.stat`, at least 44 px high; 0.11.0). Its
    /// accessible name is what it says (label, value, delta, note). A server-rendered page has no
    /// script, so there is no button: what acts is a form beside it.
    pub fn href(mut self, href: impl Into<String>) -> Stat {
        self.href = Some(href.into());
        self
    }

    /// The change since a reference (a rendered `delta(..)`), under the value.
    pub fn delta(mut self, delta: impl Render) -> Stat {
        self.delta = Some(delta.render());
        self
    }

    /// A small line under the value ("since Monday", "of 12 bots").
    pub fn note(mut self, note: impl Render) -> Stat {
        self.note = Some(note.render());
        self
    }

    /// A sparkline (or any small drawing) beside the value; it is hidden from a screen reader
    /// by its own markup, so the value must say what it shows.
    pub fn spark(mut self, spark: impl Render) -> Stat {
        self.spark = Some(spark.render());
        self
    }

    /// An extra class of the app on the tile (layout only).
    pub fn class(mut self, class: impl Into<String>) -> Stat {
        self.class = Some(class.into());
        self
    }
}

impl Render for Stat {
    fn render(&self) -> Markup {
        let class = class_list("stat", &[self.class.as_deref()]);
        // A link holds phrasing only, so its parts are spans; the stylesheet draws them as it
        // draws the paragraphs of a plain tile.
        let part = |name: &str, text: &Markup| {
            html! {
                @if self.href.is_some() {
                    span class=(name) { (text) }
                } @else {
                    p class=(name) { (text) }
                }
            }
        };
        let inside = html! {
            (part("stat-label", &self.label))
            (part("stat-value", &self.value))
            @if let Some(delta) = &self.delta {
                (delta)
            }
            @if let Some(note) = &self.note {
                (part("stat-note", note))
            }
            @if let Some(spark) = &self.spark {
                span class="stat-spark" { (spark) }
            }
        };
        html! {
            @if let Some(href) = &self.href {
                a class=(class) href=(href) { (inside) }
            } @else {
                div class=(class) { (inside) }
            }
        }
    }
}

// ---- ColorKey --------------------------------------------------------------------------------

/// What the swatches beside some texts stand for, outside a chart (0.11.0): a list that wraps,
/// each entry a swatch (a chart series slot or a tone; solid, dashed or outline) and its text.
/// The swatch is for the eye (`aria-hidden`), the shapes tell entries apart without colour (in
/// Windows high contrast a solid swatch of series slot 2 and up has its chart series' dash; two
/// entries of one tone need marks of their own). Twin of aba-ui's `ColorKey`.
///
/// ```
/// use aba_kit::ui::{ColorKey, KeyColor, KeyEntry};
/// use maud::Render;
///
/// let key = ColorKey::new([KeyEntry::new("Missed", KeyColor::Danger).outline()]);
/// let html = key.render().into_string();
/// assert!(html.contains(r#"<span class="key-mark key-danger outline" aria-hidden="true">"#));
/// ```
#[derive(Debug, Clone)]
pub struct ColorKey {
    entries: Vec<KeyEntry>,
    label: Option<String>,
    class: Option<String>,
}

impl ColorKey {
    pub fn new(entries: impl IntoIterator<Item = KeyEntry>) -> ColorKey {
        ColorKey {
            entries: entries.into_iter().collect(),
            label: None,
            class: None,
        }
    }

    /// Names the list for a screen reader.
    pub fn label(mut self, label: impl Into<String>) -> ColorKey {
        self.label = Some(label.into());
        self
    }

    /// An extra class of the app on the list (layout only).
    pub fn class(mut self, class: impl Into<String>) -> ColorKey {
        self.class = Some(class.into());
        self
    }
}

impl Render for ColorKey {
    fn render(&self) -> Markup {
        html! {
            ul class=(class_list("color-key", &[self.class.as_deref()]))
                aria-label=[self.label.as_deref()] {
                @for entry in &self.entries {
                    li {
                        span class=(entry.mark_class()) aria-hidden="true" {}
                        span class="key-text" { (entry.text) }
                    }
                }
            }
        }
    }
}

/// A row of [`Stat`] tiles that fills the width and wraps: as many tiles of at least 9.5 rem as
/// fit (six tiles stand in one row at 1280 px, two in a column on a phone).
#[derive(Debug, Clone, Default)]
pub struct Stats {
    items: Vec<Stat>,
}

impl Stats {
    pub fn new(items: impl IntoIterator<Item = Stat>) -> Stats {
        Stats {
            items: items.into_iter().collect(),
        }
    }

    /// One more tile at the end.
    pub fn stat(mut self, stat: Stat) -> Stats {
        self.items.push(stat);
        self
    }
}

impl Render for Stats {
    fn render(&self) -> Markup {
        html! {
            div class="stats" {
                @for item in &self.items {
                    (item)
                }
            }
        }
    }
}

// ---- FilterBar -------------------------------------------------------------------------------

/// One row of filters (range chips, a generation filter, a search link): a named group of what
/// the app puts in with [`FilterBar::item`]. `sticky(true)` keeps it in view under the page's
/// top (`--sticky-top`, an app with a header of its own sets it) while a long table or a stack
/// of charts scrolls under it; its background is opaque. It never wraps: a row that is too wide
/// scrolls sideways.
///
/// ```
/// use aba_kit::{Lang, ui::{FilterBar, LinkChip, link_chips}};
///
/// let bar = FilterBar::new(Lang::English)
///     .sticky(true)
///     .item(link_chips("Range", [LinkChip::new("Week", "?r=w").current(true)]));
/// let html = maud::Render::render(&bar).into_string();
/// assert!(html.starts_with(r#"<div class="filter-bar sticky" role="group" aria-label="Filters">"#));
/// ```
#[derive(Debug, Clone)]
pub struct FilterBar {
    lang: Lang,
    sticky: bool,
    label: Option<String>,
    items: Vec<Markup>,
}

impl FilterBar {
    /// A bar named with the built-in text ("Filters" / "Filter") in `lang`.
    pub fn new(lang: Lang) -> FilterBar {
        FilterBar {
            lang,
            sticky: false,
            label: None,
            items: Vec::new(),
        }
    }

    /// Whether the bar sticks (`position: sticky` at `--sticky-top`).
    pub fn sticky(mut self, sticky: bool) -> FilterBar {
        self.sticky = sticky;
        self
    }

    /// The group's accessible name, in place of the built-in one.
    pub fn label(mut self, label: impl Into<String>) -> FilterBar {
        self.label = Some(label.into());
        self
    }

    /// One more control (chips, a link, a form) at the end of the row.
    pub fn item(mut self, item: impl Render) -> FilterBar {
        self.items.push(item.render());
        self
    }
}

impl Render for FilterBar {
    fn render(&self) -> Markup {
        let name = self
            .label
            .as_deref()
            .unwrap_or(texts(self.lang).data.filters);
        html! {
            div class=(if self.sticky { "filter-bar sticky" } else { "filter-bar" })
                role="group" aria-label=(name) {
                @for item in &self.items {
                    (item)
                }
            }
        }
    }
}

// ---- MonthStepper ----------------------------------------------------------------------------

/// A calendar month, for [`MonthStepper`]: ordered by year, then month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Month {
    year: i32,
    month: u8,
}

impl Month {
    /// The month `month` (1 to 12; a number outside is clamped) of `year`.
    pub fn new(year: i32, month: u32) -> Month {
        Month {
            year,
            month: month.clamp(1, 12) as u8,
        }
    }

    /// The month `day` is in.
    pub fn of(day: Day) -> Month {
        let (year, month, _) = day.ymd();
        Month::new(year, month)
    }

    pub fn year(self) -> i32 {
        self.year
    }

    /// 1 (January) to 12.
    pub fn number(self) -> u32 {
        u32::from(self.month)
    }

    /// The month before (December of the year before for January).
    pub fn previous(self) -> Month {
        if self.month == 1 {
            Month::new(self.year.saturating_sub(1), 12)
        } else {
            Month::new(self.year, u32::from(self.month) - 1)
        }
    }

    /// The month after (January of the year after for December).
    pub fn next(self) -> Month {
        if self.month == 12 {
            Month::new(self.year.saturating_add(1), 1)
        } else {
            Month::new(self.year, u32::from(self.month) + 1)
        }
    }

    /// `self` held between `min` and `max` (either may be missing). When `min` is after `max`
    /// the later bound wins, so the result never leaves `max`.
    pub fn clamped(self, min: Option<Month>, max: Option<Month>) -> Month {
        let low = min.map_or(self, |m| self.max(m));
        max.map_or(low, |m| low.min(m))
    }

    /// `2026-12`, the form a query string and a `<time datetime>` take.
    pub fn iso(self) -> String {
        format!("{:04}-{:02}", self.year, self.month)
    }

    /// The month of `2026-12` (a trailing day `2026-12-31` is accepted); `None` for anything else.
    pub fn parse(text: &str) -> Option<Month> {
        let mut parts = text.trim().splitn(3, '-');
        let year = parts.next()?.parse::<i32>().ok()?;
        let month = parts.next()?.parse::<u32>().ok()?;
        let day_ok = parts
            .next()
            .is_none_or(|d| d.parse::<u32>().is_ok_and(|d| (1..=31).contains(&d)));
        ((1..=12).contains(&month) && day_ok).then(|| Month::new(year, month))
    }

    /// "Dec 2026" in English, "Dez. 2026" in German.
    pub fn label(self, lang: Lang) -> String {
        format!("{} {}", month_short(lang, self.number()), self.year)
    }
}

/// A month with one step back and one forward: two links (`href` writes the address of a month)
/// and the month as text between them. At the `min` or `max` month the step that would leave
/// the range is not a link any more (`aria-disabled`); the shown month is held inside the range
/// first.
///
/// ```
/// use aba_kit::{Lang, ui::{Month, MonthStepper}};
///
/// let stepper = MonthStepper::new(Lang::English, Month::new(2026, 12), |m| format!("/m/{}", m.iso()))
///     .max(Month::new(2026, 12));
/// let html = maud::Render::render(&stepper).into_string();
/// assert!(html.contains(r#"href="/m/2026-11""#) && !html.contains("/m/2027-01"));
/// ```
pub struct MonthStepper {
    lang: Lang,
    month: Month,
    href: Box<dyn Fn(Month) -> String + Send + Sync>,
    min: Option<Month>,
    max: Option<Month>,
}

impl MonthStepper {
    pub fn new(
        lang: Lang,
        month: Month,
        href: impl Fn(Month) -> String + Send + Sync + 'static,
    ) -> MonthStepper {
        MonthStepper {
            lang,
            month,
            href: Box::new(href),
            min: None,
            max: None,
        }
    }

    /// The first month the person may go to.
    pub fn min(mut self, min: Month) -> MonthStepper {
        self.min = Some(min);
        self
    }

    /// The last month the person may go to.
    pub fn max(mut self, max: Month) -> MonthStepper {
        self.max = Some(max);
        self
    }

    /// One step: a link to `target`, or the disabled stand-in when `target` is outside the range.
    fn step(&self, target: Month, allowed: bool, label: &str, icon_of: Icon) -> Markup {
        html! {
            @if allowed {
                a class="month-step" href=((self.href)(target)) aria-label=(label) { (icon(icon_of)) }
            } @else {
                a class="month-step" role="link" aria-disabled="true" aria-label=(label) { (icon(icon_of)) }
            }
        }
    }
}

impl Render for MonthStepper {
    fn render(&self) -> Markup {
        let t = texts(self.lang).data;
        let shown = self.month.clamped(self.min, self.max);
        let previous = shown.previous();
        let next = shown.next();
        let can_go = |target: Month| target.clamped(self.min, self.max) == target;
        html! {
            nav class="month-stepper" aria-label=(t.month) {
                (self.step(previous, can_go(previous), t.previous_month, Icon::ChevronLeft))
                time class="month-label" datetime=(shown.iso()) { (shown.label(self.lang)) }
                (self.step(next, can_go(next), t.next_month, Icon::ChevronRight))
            }
        }
    }
}

// ---- RangePresets ----------------------------------------------------------------------------

/// The time ranges of a page (Today, Week, Month, All; 30 days, 90 days, 12 months) as link
/// chips: `presets` are the keys with their texts, `current` is the key the page shows (its chip
/// carries `aria-current="page"`), `href` writes the address of a key. `label` names the group
/// (`None`: the built-in "Time range" / "Zeitraum" of `lang`).
///
/// ```
/// use aba_kit::{Lang, ui::range_presets};
///
/// let bar = range_presets(Lang::English, None, &"w", [("d", "Day"), ("w", "Week")], |k| format!("?r={k}"));
/// assert!(bar.into_string().contains(r#"<a class="chip" href="?r=w" aria-current="page">Week</a>"#));
/// ```
pub fn range_presets<K: PartialEq>(
    lang: Lang,
    label: Option<&str>,
    current: &K,
    presets: impl IntoIterator<Item = (K, impl Render)>,
    href: impl Fn(&K) -> String,
) -> Markup {
    let name = label.unwrap_or(texts(lang).data.range);
    html! {
        nav class="chips range-presets" aria-label=(name) {
            @for (key, text) in presets {
                a class="chip" href=(href(&key)) aria-current=[(key == *current).then_some("page")] {
                    (text)
                }
            }
        }
    }
}

// ---- DayGroups -------------------------------------------------------------------------------

/// Rows grouped under their day, newest or oldest first as the app orders them: one
/// `div.day-group` per [`DayGroups::day`], a heading with the day ("16 Dec 2026" in `lang`) as
/// `<time>`, then a list of the rows the app passes. `sticky(true)` keeps the heading of the
/// day being read at the top of its group.
///
/// ```
/// use aba_kit::{Lang, ui::DayGroups};
/// use aba_kit::ui::Day;
///
/// let groups = DayGroups::new(Lang::English).day(Day::from_ymd(2026, 12, 16).unwrap(), ["Rent", "Coffee"]);
/// let html = maud::Render::render(&groups).into_string();
/// assert!(html.contains(">16 Dec 2026</time>") && html.contains("<li>Coffee</li>"));
/// ```
pub struct DayGroups {
    lang: Lang,
    sticky: bool,
    groups: Vec<(Day, Vec<Markup>)>,
}

impl DayGroups {
    pub fn new(lang: Lang) -> DayGroups {
        DayGroups {
            lang,
            sticky: false,
            groups: Vec::new(),
        }
    }

    /// The day headings stick to the top of the scrolling page at `--sticky-top`; under a sticky
    /// FilterBar the app sets `--filter-bar-h` to the bar's height so the headings sit below it.
    pub fn sticky(mut self, sticky: bool) -> DayGroups {
        self.sticky = sticky;
        self
    }

    /// One more day with its rows; each row becomes one `li`. A day without rows is left out.
    pub fn day<R: Render>(mut self, day: Day, rows: impl IntoIterator<Item = R>) -> DayGroups {
        let rows: Vec<Markup> = rows.into_iter().map(|row| row.render()).collect();
        if !rows.is_empty() {
            self.groups.push((day, rows));
        }
        self
    }
}

impl Render for DayGroups {
    fn render(&self) -> Markup {
        html! {
            div class=(if self.sticky { "day-groups sticky" } else { "day-groups" }) {
                @for (day, rows) in &self.groups {
                    div class="day-group" {
                        h3 class="day-heading" {
                            time datetime=(day.iso()) { (day_label_long(self.lang, *day)) }
                        }
                        ul class="day-rows" {
                            @for row in rows {
                                li { (row) }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn months_step_over_the_year_and_clamp() {
        let dec = Month::new(2026, 12);
        assert_eq!(dec.next(), Month::new(2027, 1));
        assert_eq!(Month::new(2027, 1).previous(), dec);
        assert_eq!(Month::new(2026, 0), Month::new(2026, 1));
        assert_eq!(Month::new(2026, 99), dec);
        let (min, max) = (Month::new(2026, 3), Month::new(2026, 9));
        assert_eq!(dec.clamped(Some(min), Some(max)), max);
        assert_eq!(Month::new(2025, 1).clamped(Some(min), Some(max)), min);
        assert_eq!(dec.clamped(Some(min), None), dec);
        assert_eq!(dec.clamped(None, None), dec);
        // A range that is the wrong way round holds the month at its upper bound.
        assert_eq!(Month::new(2026, 6).clamped(Some(max), Some(min)), min);
        assert!(Month::new(2025, 12) < Month::new(2026, 1));
    }

    #[test]
    fn a_month_is_written_and_read_as_iso() {
        assert_eq!(Month::new(2026, 3).iso(), "2026-03");
        assert_eq!(Month::parse("2026-03"), Some(Month::new(2026, 3)));
        assert_eq!(Month::parse("2026-03-31"), Some(Month::new(2026, 3)));
        for junk in [
            "",
            "2026",
            "2026-13",
            "2026-00",
            "x-1",
            "2026-",
            "2026-03-xyz",
            "2026-03-",
        ] {
            assert_eq!(Month::parse(junk), None, "{junk}");
        }
        assert_eq!(
            Month::of(Day::from_ymd(2026, 12, 16).unwrap()),
            Month::new(2026, 12)
        );
    }

    #[test]
    fn the_density_attribute_is_written_for_compact_only() {
        assert_eq!(Density::Compact.attribute(), Some("compact"));
        assert_eq!(Density::Comfortable.attribute(), None);
        assert_eq!(Density::default(), Density::Comfortable);
    }

    #[test]
    fn a_day_without_rows_is_left_out() {
        let day = Day::from_ymd(2026, 12, 16).unwrap();
        let none: [&str; 0] = [];
        let html = DayGroups::new(Lang::English)
            .day(day, none)
            .render()
            .into_string();
        assert_eq!(html, r#"<div class="day-groups"></div>"#);
    }
}

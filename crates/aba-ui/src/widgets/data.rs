//! The data widgets (Stat and Stats, FilterBar, MonthStepper, RangePresets and the compact
//! [`Density`]); the Leptos DayGroupList has a file of its own (`daygroup`). The markup and the
//! class names are docs/charts.md ("Data widgets"), the fixtures `tests/contract/data/`, the
//! maud twins `aba_kit::ui::{Stat, Stats, FilterBar, MonthStepper, range_presets}`.
//!
//! | Widget | Markup | Twin's fixture |
//! |---|---|---|
//! | [`Stat`], [`Stats`] | `div.stats > div.stat` | `data/stat*`, `data/stats` (equal in both twins) |
//! | [`FilterBar`] | `div.filter-bar[.sticky]` | `data/filter-bar*` (equal in both twins) |
//! | [`MonthStepper`] | `nav.month-stepper`: two links and the month as text | `data/month-stepper*` (equal in both twins) |
//! | [`RangePresets`] | `nav.chips.range-presets > a.chip` | `data/range-presets` (equal in both twins) |
//!
//! A Stat's delta and spark are slots (`ViewFn`): pass `Delta` and `Sparkline` of the value and
//! chart widgets. The compact [`Density`] is `AppFrame`'s `density` prop; it writes
//! `data-density="compact"` on `<html>`, the stylesheet does the rest (`20-shell.css`,
//! `57-data.css`).
//!
//! 0.11.0: a [`Stat`] with `href` or `on_click` is as a whole a link or a button (`a.stat`,
//! `button.stat`; fixtures `data/stat-link`, `widgets/stat-button`), and [`ColorKey`], a key of
//! swatches and their texts outside a chart (`ul.color-key`; fixture `widgets/color-key`).

use aba_core::Lang;
use aba_core::chart::Day;
pub use aba_core::key::{KeyColor, KeyEntry, KeyMark};
use leptos::prelude::*;

use super::common::{class_attr, join_class};
use crate::icon::{Icon, icon};
use crate::lang::{text_or, use_lang};

// ---- density ---------------------------------------------------------------------------------

/// How much a page shows per screen. `Compact` is for the data apps (a table of 40 rows, six
/// tiles in a row): the base text 14 px, a table row 33 px, a chip 32 px and a narrower side
/// navigation; every target stays 44 px under `(pointer: coarse)`. `AppFrame`'s `density` prop
/// writes it as `data-density="compact"` on `<html>`; the comfortable density writes nothing.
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

/// One figure with its name: a tile of [`Stats`]. The delta (`<Delta/>`) and the spark
/// (`<Sparkline/>`, `aria-hidden`: the value is the text) are slots; the note is a small line
/// under the value. With `href` or `on_click` the whole tile is the target, at least 44 px high,
/// and its accessible name is what it says (label, value, delta, note).
///
/// ```ignore
/// <Stats>
///     <Stat label="Balance" value="1,204.50" note="since Monday"
///           delta=|| view! { <Delta value=2.1 kind=DeltaKind::Pct /> } />
///     <Stat label="Waiting for you" value="3" href="/tasks" />
///     <Stat label="Best streak" value="12" on_click=Callback::new(move |()| open.set(true)) />
/// </Stats>
/// ```
#[component]
pub fn Stat(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] value: Signal<String>,
    /// The change since a reference, under the value.
    #[prop(optional, into)]
    delta: Option<ViewFn>,
    /// A small line under the value.
    #[prop(optional, into)]
    note: MaybeProp<String>,
    /// A sparkline (or any small drawing) beside the value.
    #[prop(optional, into)]
    spark: Option<ViewFn>,
    /// The whole tile is a link to here (`a.stat`; 0.11.0).
    #[prop(optional, into)]
    href: MaybeProp<String>,
    /// The whole tile is a button that runs this (`button.stat`); with `href` it runs before
    /// the browser or the router follows the link (0.11.0).
    #[prop(optional)]
    on_click: Option<Callback<()>>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    // A link or a button holds phrasing only, so its parts are spans; the stylesheet draws them
    // as it draws the paragraphs of a plain tile.
    let inside = move |target: bool| {
        let part = move |name: &'static str, text: Signal<String>| {
            if target {
                view! { <span class=name>{move || text.get()}</span> }.into_any()
            } else {
                view! { <p class=name>{move || text.get()}</p> }.into_any()
            }
        };
        view! {
            {part("stat-label", label)}
            {part("stat-value", value)}
            {delta.clone().map(|delta| move || delta.run())}
            {move || {
                note.get()
                    .map(|note| {
                        if target {
                            view! { <span class="stat-note">{note}</span> }.into_any()
                        } else {
                            view! { <p class="stat-note">{note}</p> }.into_any()
                        }
                    })
            }}
            {spark
                .clone()
                .map(|spark| view! { <span class="stat-spark">{move || spark.run()}</span> })}
        }
    };
    // Only whether there is a link decides what the tile is, so a changing address keeps it (and
    // the focus on it).
    let linked = Memo::new(move |_| href.get().is_some());
    move || match (linked.get(), on_click) {
        (true, click) => view! {
            <a
                class=class_attr("stat", class)
                href=move || href.get()
                on:click=move |_| {
                    if let Some(callback) = click {
                        callback.run(());
                    }
                }
            >
                {inside(true)}
            </a>
        }
        .into_any(),
        (false, Some(click)) => view! {
            <button class=class_attr("stat", class) type="button" on:click=move |_| click.run(())>
                {inside(true)}
            </button>
        }
        .into_any(),
        (false, None) => {
            view! { <div class=class_attr("stat", class)>{inside(false)}</div> }.into_any()
        }
    }
}

/// A row of [`Stat`] tiles that fills the width and wraps: as many tiles of at least 9.5 rem as
/// fit (six tiles stand in one row at 1280 px, two in a column on a phone).
#[component]
pub fn Stats(
    #[prop(optional, into)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! { <div class=class_attr("stats", class)>{children()}</div> }
}

// ---- ColorKey --------------------------------------------------------------------------------

/// What the swatches beside some texts stand for, outside a chart (0.11.0): a list that wraps,
/// each entry a swatch ([`KeyColor`]: a chart series slot or a tone; [`KeyMark`]: solid, dashed
/// or outline) and its text. The swatch is for the eye (`aria-hidden`): the text says what the
/// entry is, and the shapes tell entries apart without colour. In Windows high contrast a solid
/// swatch of series slot 2 and up is a bar with the dash its chart series has; entries of one tone,
/// or of a series and a tone, need marks of their own.
///
/// ```ignore
/// use aba_ui::geometry::Slot;
///
/// <ColorKey label="Key" entries=vec![
///     KeyEntry::new("Done", KeyColor::Series(Slot::nth(0))),
///     KeyEntry::new("Planned", KeyColor::Series(Slot::nth(0))).dashed(),
///     KeyEntry::new("Missed", KeyColor::Danger).outline(),
/// ] />
/// ```
#[component]
pub fn ColorKey(
    /// The entries, in order; a signal follows its changes.
    #[prop(into)]
    entries: Signal<Vec<KeyEntry>>,
    /// Names the list for a screen reader.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <ul class=class_attr("color-key", class) aria-label=move || label.get()>
            {move || {
                entries
                    .get()
                    .into_iter()
                    .map(|entry| {
                        let mark = entry.mark_class();
                        view! {
                            <li>
                                <span class=mark aria-hidden="true"></span>
                                <span class="key-text">{entry.text}</span>
                            </li>
                        }
                    })
                    .collect_view()
            }}
        </ul>
    }
}

// ---- FilterBar -------------------------------------------------------------------------------

/// One row of filters (range chips, a generation filter): a named group of what the app puts
/// in. `sticky` keeps it in view under the page's top (`--sticky-top`, an app with a header of
/// its own sets it) while a long table or a stack of charts scrolls under it; its background is
/// opaque. It never wraps: a row that is too wide scrolls sideways.
#[component]
pub fn FilterBar(
    /// Keeps the bar in view while the page scrolls.
    #[prop(optional, into)]
    sticky: Signal<bool>,
    /// The group's accessible name; the built-in "Filters" / "Filter" by default.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let name = text_or(label, |t| t.data.filters);
    let bar_class = move || {
        let own = if sticky.get() {
            "filter-bar sticky"
        } else {
            "filter-bar"
        };
        join_class(own, class.get())
    };
    view! {
        <div class=bar_class role="group" aria-label=move || name.get()>
            {children()}
        </div>
    }
}

// ---- MonthStepper ----------------------------------------------------------------------------

/// A calendar month, for [`MonthStepper`]: ordered by year, then month. (The maud twin has its
/// own `aba_kit::ui::Month` with the same methods; the two are separate types.)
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

    /// `2026-12`, the form an option's value takes.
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
        format!(
            "{} {}",
            aba_core::chart::month_short(lang, self.number()),
            self.year
        )
    }
}

/// A month with one step back and one forward and the month as text between them: two links
/// (`href` writes the address of a month, the app's router or the browser follows it, so the
/// month is a part of the address) and the maud twin's markup, byte for byte
/// (`aba_kit::ui::MonthStepper`). At the `min` or `max` month the step that would leave the
/// range is not a link any more (`aria-disabled`); the month shown is held inside the range
/// first. `on_step` runs on a click on a step (the link still leads on), for an app that keeps
/// the month in a signal as well.
///
/// ```ignore
/// <MonthStepper month=month href=|m| format!("/month/{}", m.iso()) max=Month::new(2026, 12) />
/// ```
#[component]
pub fn MonthStepper(
    /// The month shown.
    #[prop(into)]
    month: Signal<Month>,
    /// The address of a month.
    #[prop(into)]
    href: Callback<Month, String>,
    /// The first month the person may go to.
    #[prop(optional)]
    min: Option<Month>,
    /// The last month the person may go to.
    #[prop(optional)]
    max: Option<Month>,
    /// Runs on a click on a step, with the month it leads to.
    #[prop(optional)]
    on_step: Option<Callback<Month>>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let lang = use_lang();
    let name = text_or(MaybeProp::default(), |t| t.data.month);
    let previous_label = text_or(MaybeProp::default(), |t| t.data.previous_month);
    let next_label = text_or(MaybeProp::default(), |t| t.data.next_month);
    let shown = move || month.get().clamped(min, max);
    let step = move |forward: bool, label: Signal<String>, which: Icon| {
        let target = move || {
            let now = shown();
            if forward { now.next() } else { now.previous() }
        };
        move || {
            let to = target();
            if to.clamped(min, max) == to {
                view! {
                    <a
                        class="month-step"
                        href=href.run(to)
                        aria-label=move || label.get()
                        on:click=move |_| {
                            if let Some(on_step) = on_step {
                                on_step.run(to);
                            }
                        }
                    >
                        {icon(which)}
                    </a>
                }
                .into_any()
            } else {
                view! {
                    <a class="month-step" role="link" aria-disabled="true" aria-label=move || label.get()>
                        {icon(which)}
                    </a>
                }
                .into_any()
            }
        }
    };
    view! {
        <nav class=class_attr("month-stepper", class) aria-label=move || name.get()>
            {step(false, previous_label, Icon::ChevronLeft)}
            <time class="month-label" datetime=move || shown().iso()>
                {move || shown().label(lang.get())}
            </time>
            {step(true, next_label, Icon::ChevronRight)}
        </nav>
    }
}

// ---- RangePresets ----------------------------------------------------------------------------

/// The time ranges of a page (Today, Week, Month, All; 30 days, 90 days, 12 months) as link
/// chips of the app's own range type, the maud twin's markup byte for byte
/// (`aba_kit::ui::range_presets`): `presets` are the values with their texts, `current` the
/// range the page shows (its chip carries `aria-current="page"`), `href` writes the address of
/// a range.
///
/// ```ignore
/// <RangePresets current=range href=|r| format!("?r={}", r.key())
///     presets=vec![(Range::Week, "Week".into()), (Range::All, "All".into())] />
/// ```
#[component]
pub fn RangePresets<T>(
    /// Each range's value and text, in order.
    presets: Vec<(T, Signal<String>)>,
    /// The range the page shows.
    #[prop(into)]
    current: Signal<T>,
    /// The address of a range.
    #[prop(into)]
    href: Callback<T, String>,
    /// The group's name; the built-in "Time range" / "Zeitraum" by default.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let name = text_or(label, |t| t.data.range);
    let chips = presets
        .into_iter()
        .map(|(key, text)| {
            let at = key.clone();
            let target = key.clone();
            view! {
                <a
                    class="chip"
                    href=move || href.run(target.clone())
                    aria-current=move || (current.get() == at).then_some("page")
                >
                    {move || text.get()}
                </a>
            }
        })
        .collect_view();
    view! {
        <nav class=class_attr("chips range-presets", class) aria-label=move || name.get()>
            {chips}
        </nav>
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
        assert_eq!(Month::new(2026, 12).label(Lang::English), "Dec 2026");
        assert_eq!(Month::new(2026, 3).label(Lang::German), "März 2026");
    }

    #[test]
    fn the_density_attribute_is_written_for_compact_only() {
        assert_eq!(Density::Compact.attribute(), Some("compact"));
        assert_eq!(Density::Comfortable.attribute(), None);
        assert_eq!(Density::default(), Density::Comfortable);
    }
}

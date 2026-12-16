//! The maud data widgets (Stat, FilterBar, MonthStepper, RangePresets, DayGroups) against their
//! fixtures in tests/contract/data/, as the tests in `contract_maud.rs` do. Start with
//! `use super::*;` to get `check` and `EN`.

use super::*;

use aba_kit::ui::{Day, DayGroups, FilterBar, Month, MonthStepper, Stat, Stats, range_presets};

/// Every fixture this file compares, as `data/<name>`; `contract_maud.rs` checks, with
/// `value.rs`, that the `data/` folder is covered completely.
pub(super) const TESTED: &[&str] = &[
    "maud/day-groups",
    "data/filter-bar",
    "data/filter-bar-sticky",
    "data/month-stepper",
    "data/month-stepper-max",
    "data/range-presets",
    "data/stat",
    "data/stat-full",
    "data/stats",
];

/// A drawing the app passes as a spark: no class of its own.
fn spark() -> Markup {
    html! {
        svg viewBox="0 0 10 4" aria-hidden="true" focusable="false" {
            path d="M0 4L10 0" {}
        }
    }
}

fn range_chips() -> Markup {
    html! {
        nav class="chips" aria-label="Range" {
            a class="chip" href="?r=w" aria-current="page" { "Week" }
            a class="chip" href="?r=m" { "Month" }
        }
    }
}

#[test]
fn a_stat_matches_its_fixtures() {
    check("data/stat", Stat::new("Balance", "1,204.50").render());
    check(
        "data/stat-full",
        Stat::new("Balance", "1,204.50")
            // The slots in another order than the markup: the tile writes its own order.
            .spark(spark())
            .note("since Monday")
            .delta(html! { span class="delta up" { "+2.1 %" } })
            .render(),
    );
}

#[test]
fn stats_are_a_row_of_tiles() {
    check(
        "data/stats",
        Stats::new([Stat::new("Balance", "1,204.50")])
            .stat(Stat::new("Bots", "12").note("of 40"))
            .render(),
    );
}

#[test]
fn an_apps_class_follows_the_widgets_own_and_the_value_is_escaped() {
    let tile = Stat::new("A & B", "<1>")
        .class("mine")
        .render()
        .into_string();
    assert!(tile.starts_with(r#"<div class="stat mine">"#), "{tile}");
    assert!(
        tile.contains("A &amp; B") && tile.contains("&lt;1&gt;"),
        "{tile}"
    );
}

#[test]
fn a_filter_bar_holds_the_apps_filters() {
    check(
        "data/filter-bar",
        FilterBar::new(EN).item(range_chips()).render(),
    );
    check(
        "data/filter-bar-sticky",
        FilterBar::new(EN)
            .sticky(true)
            .label("Bot filters")
            .item(range_chips())
            .item(html! {
                nav class="chips" aria-label="Generation" {
                    a class="chip" href="?g=2" aria-current="page" { "Gen 2" }
                }
            })
            .render(),
    );
}

#[test]
fn a_filter_bar_is_named_in_german_without_a_label() {
    let html = FilterBar::new(Lang::German).render().into_string();
    assert_eq!(
        html,
        r#"<div class="filter-bar" role="group" aria-label="Filter"></div>"#
    );
}

#[test]
fn a_month_stepper_has_two_links_and_the_month() {
    check(
        "data/month-stepper",
        MonthStepper::new(EN, Month::new(2026, 12), |m| format!("/m/{}", m.iso())).render(),
    );
}

#[test]
fn the_month_stepper_holds_the_month_inside_its_range() {
    let href = |m: Month| format!("/m/{}", m.iso());
    // At the last month, and given one past it: the same bar, the step forward is no link.
    for given in [Month::new(2026, 12), Month::new(2027, 5)] {
        check(
            "data/month-stepper-max",
            MonthStepper::new(Lang::German, given, href)
                .min(Month::new(2026, 1))
                .max(Month::new(2026, 12))
                .render(),
        );
    }
    // At the first month the step back is the one that is no link.
    let first = MonthStepper::new(EN, Month::new(2025, 6), href)
        .min(Month::new(2026, 1))
        .max(Month::new(2026, 12))
        .render()
        .into_string();
    assert!(first.contains(r#"datetime="2026-01""#), "{first}");
    assert_eq!(first.matches("<a ").count(), 2, "{first}");
    assert!(
        !first.contains("/m/2025-12") && first.contains("/m/2026-02"),
        "{first}"
    );
    assert!(first.contains(r#"role="link" aria-disabled="true" aria-label="Previous month""#));
    // A range of one month has no link at all.
    let only = MonthStepper::new(EN, Month::new(2026, 3), href)
        .min(Month::new(2026, 3))
        .max(Month::new(2026, 3))
        .render()
        .into_string();
    assert!(!only.contains("href"), "{only}");
}

#[test]
fn range_presets_are_link_chips_with_the_current_one_marked() {
    check(
        "data/range-presets",
        range_presets(
            EN,
            None,
            &"w",
            [("d", "Day"), ("w", "Week"), ("all", "All")],
            |key| format!("?r={key}"),
        ),
    );
    let german = range_presets(Lang::German, None, &1, [(1, "30 Tage")], |k| {
        format!("?d={k}")
    })
    .into_string();
    assert!(german.contains(r#"aria-label="Zeitraum""#), "{german}");
    let named =
        range_presets(EN, Some("Window"), &1, [(1, "1")], |k| format!("?d={k}")).into_string();
    assert!(named.contains(r#"aria-label="Window""#), "{named}");
}

#[test]
fn day_groups_put_the_rows_under_their_day() {
    let first = Day::from_ymd(2026, 12, 16).unwrap();
    let second = Day::from_ymd(2026, 12, 15).unwrap();
    check(
        "maud/day-groups",
        DayGroups::new(EN)
            .sticky(true)
            .day(first, ["Rent", "Coffee"])
            .day(second, ["Train ticket"])
            .render(),
    );
    let german = DayGroups::new(Lang::German)
        .day(first, ["Miete"])
        .render()
        .into_string();
    assert!(german.contains(">16. Dez. 2026</time>"), "{german}");
}

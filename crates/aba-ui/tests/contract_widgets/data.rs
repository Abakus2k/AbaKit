//! The markup contract of the data widgets (Stat, FilterBar, MonthStepper, RangePresets):
//! each state rendered on the host and compared with its fixture in tests/contract/data/, as
//! the tests in `contract_widgets.rs` do. Start with `use super::*;` to get `check`, `render`,
//! `text`, `aba_ui::*` and `leptos::prelude::*`. The maud twin compares the same fixtures
//! (tests/contract_maud/data.rs), so the twins write the same markup.

use super::*;

/// Every fixture of tests/contract/data/ this file compares (`data/<name>`); the coverage test
/// in `contract_widgets.rs` joins it with `value.rs`.
pub(super) const TESTED: &[&str] = &[
    "data/filter-bar",
    "data/filter-bar-sticky",
    "data/month-stepper",
    "data/month-stepper-max",
    "data/range-presets",
    "data/stat",
    "data/stat-full",
    "data/stats",
];

/// The same drawing the maud test passes as a spark.
fn spark() -> impl IntoView {
    view! {
        <svg viewBox="0 0 10 4" aria-hidden="true" focusable="false">
            <path d="M0 4L10 0"></path>
        </svg>
    }
}

fn range_chips() -> impl IntoView {
    view! {
        <nav class="chips" aria-label="Range">
            <a class="chip" href="?r=w" aria-current="page">
                "Week"
            </a>
            <a class="chip" href="?r=m">
                "Month"
            </a>
        </nav>
    }
}

fn month_href(month: Month) -> String {
    format!("/m/{}", month.iso())
}

#[test]
fn a_stat_matches_its_fixtures() {
    check(
        "data/stat",
        || view! { <Stat label="Balance" value="1,204.50" /> },
    );
    check("data/stat-full", || {
        view! {
            <Stat
                label="Balance"
                value="1,204.50"
                note="since Monday"
                delta=|| view! { <span class="delta up">"+2.1 %"</span> }
                spark=spark
            />
        }
    });
}

#[test]
fn stats_are_a_row_of_tiles() {
    check("data/stats", || {
        view! {
            <Stats>
                <Stat label="Balance" value="1,204.50" />
                <Stat label="Bots" value="12" note="of 40" />
            </Stats>
        }
    });
}

#[test]
fn a_stat_follows_its_signals_and_takes_the_apps_class() {
    let html = render(Lang::English, || {
        let value = RwSignal::new("1".to_string());
        value.set("2".to_string());
        view! { <Stat label="Count" value class="muted" /> }
    });
    assert!(html.contains(r#"class="stat muted""#), "{html}");
    assert!(html.contains(">2</p>"), "{html}");
}

#[test]
fn a_filter_bar_holds_the_apps_filters() {
    check("data/filter-bar", || {
        view! { <FilterBar>{range_chips()}</FilterBar> }
    });
    check("data/filter-bar-sticky", || {
        view! {
            <FilterBar sticky=true label="Bot filters">
                {range_chips()}
                <nav class="chips" aria-label="Generation">
                    <a class="chip" href="?g=2" aria-current="page">
                        "Gen 2"
                    </a>
                </nav>
            </FilterBar>
        }
    });
    let german = render(Lang::German, || view! { <FilterBar>"x"</FilterBar> });
    assert!(german.contains(r#"aria-label="Filter""#), "{german}");
    let signal = render(Lang::English, || {
        let sticky = RwSignal::new(false);
        sticky.set(true);
        view! { <FilterBar sticky>"x"</FilterBar> }
    });
    assert!(signal.contains(r#"class="filter-bar sticky""#), "{signal}");
}

#[test]
fn a_month_stepper_has_two_links_and_the_month() {
    check("data/month-stepper", || {
        let month = RwSignal::new(Month::new(2026, 12));
        view! { <MonthStepper month href=month_href /> }
    });
}

#[test]
fn the_month_stepper_holds_the_month_inside_its_range() {
    // At the last month, and given one past it: the same bar, the step forward is no link.
    for given in [Month::new(2026, 12), Month::new(2027, 5)] {
        let html = render(Lang::German, || {
            let month = RwSignal::new(given);
            view! {
                <MonthStepper
                    month
                    href=month_href
                    min=Month::new(2026, 1)
                    max=Month::new(2026, 12)
                />
            }
        });
        aba_contract::assert_fixture("data/month-stepper-max", &html);
    }
    // At the first month the step back is the one that is no link.
    let first = render(Lang::English, || {
        let month = RwSignal::new(Month::new(2025, 6));
        view! {
            <MonthStepper month href=month_href min=Month::new(2026, 1) max=Month::new(2026, 12) />
        }
    });
    assert!(first.contains(r#"datetime="2026-01""#), "{first}");
    assert_eq!(first.matches("<a ").count(), 2, "{first}");
    assert!(
        !first.contains("/m/2025-12") && first.contains("/m/2026-02"),
        "{first}"
    );
    assert!(
        first.contains(r#"role="link""#) && first.contains(r#"aria-disabled="true""#),
        "{first}"
    );
    // A range of one month has no link at all.
    let only = render(Lang::English, || {
        let month = RwSignal::new(Month::new(2026, 3));
        view! {
            <MonthStepper month href=month_href min=Month::new(2026, 3) max=Month::new(2026, 3) />
        }
    });
    assert!(!only.contains("href"), "{only}");
}

#[test]
fn range_presets_are_link_chips_with_the_current_one_marked() {
    check("data/range-presets", || {
        let range = RwSignal::new("w");
        let presets: Vec<(&str, Signal<String>)> = vec![
            ("d", Signal::stored("Day".to_string())),
            ("w", Signal::stored("Week".to_string())),
            ("all", Signal::stored("All".to_string())),
        ];
        view! { <RangePresets presets current=range href=|key: &str| format!("?r={key}") /> }
    });
    let german = render(Lang::German, || {
        let presets: Vec<(u8, Signal<String>)> = vec![(1, Signal::stored("30 Tage".to_string()))];
        view! { <RangePresets presets current=Signal::stored(1_u8) href=|d: u8| format!("?d={d}") /> }
    });
    assert!(german.contains(r#"aria-label="Zeitraum""#), "{german}");
}

#[test]
fn the_compact_density_is_an_attribute_value_and_the_frame_takes_it() {
    assert_eq!(Density::Compact.attribute(), Some("compact"));
    assert_eq!(Density::Comfortable.attribute(), None);
    // The frame renders on the host with the prop (the attribute itself is written in a
    // browser, on <html>, as `lang` is: crates/aba-browser-tests).
    let html = render(Lang::English, || {
        let nav: Vec<NavLink> = Vec::new();
        view! {
            <AppFrame app="Planner" nav path="/" density=Density::Compact>
                <p>"Body"</p>
            </AppFrame>
        }
    });
    assert!(html.contains("Body"), "{html}");
}

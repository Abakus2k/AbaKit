//! The gallery page of 0.7.0 for values that show: a progress bar whose maximum is a signal (the
//! points to the next level), plain chips with a highlighted set (primary and secondary
//! muscles in one list) and a disclosure whose count says what it counts (an active-filter count
//! a screen reader hears as "2 active filters"). `pages(area)` returns the pages this file adds to
//! `area`; `mod.rs` appends them to the area's own pages.
//!
//! The names and texts of a state that is the example of a fixture
//! (tests/contract/widgets/) are the fixture's, so a browser test can compare the live markup.

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Widgets => vec![PageDef {
            slug: "shown-values",
            title: "Shown values: a maximum that changes, highlighted chips, a count with words",
            about: "0.7.0: a progress bar whose maximum is a signal; chips of two kinds in one list; a disclosure count a screen reader hears with its meaning.",
            frame: Frame::Gallery,
            view: shown,
        }],
        _ => Vec::new(),
    }
}

fn text(s: &str) -> String {
    s.to_string()
}

/// The app's own text for a count of active filters, in the page's language: the singular or
/// the plural template, with `{n}` where the number goes.
fn filters_text(lang: Lang, n: u32) -> String {
    match (lang, n == 1) {
        (Lang::English, true) => "{n} active filter",
        (Lang::English, false) => "{n} active filters",
        (Lang::German, true) => "{n} aktiver Filter",
        (Lang::German, false) => "{n} aktive Filter",
    }
    .to_string()
}

fn shown() -> AnyView {
    // The XP bar: the points to the next level change with the level; the bar is not drawn again.
    let level = RwSignal::new(1_u32);
    let points = RwSignal::new(40.0_f64);
    let to_next = Signal::derive(move || f64::from(level.get()) * 250.0);
    let level_label = Signal::derive(move || format!("Level {}", level.get()));
    let level_up = Callback::new(move |()| {
        level.update(|n| *n += 1);
        points.set(40.0);
    });
    let add_points = Callback::new(move |()| points.update(|p| *p += 100.0));
    // The filter count.
    let lang = use_lang();
    let filters = RwSignal::new(2_u32);
    let count_label = Signal::derive(move || filters_text(lang.get(), filters.get()));
    let add_filter = Callback::new(move |()| filters.update(|n| *n += 1));
    let clear_filters = Callback::new(move |()| filters.set(0));
    view! {
        {state(
            "xp-bar",
            view! {
                <ProgressBar
                    label=level_label
                    value=points
                    max=to_next
                    value_text=Signal::derive(move || {
                        format!("{} of {}", points.get(), to_next.get())
                    })
                />
                <Button label="Add 100 points" id="add-points" on_click=add_points />
                <Button label="Level up" id="level-up" on_click=level_up />
            },
        )}
        {state(
            "meter-max-signal",
            view! {
                <Meter label="Protein" value=62.0 max=to_next value_text="62 g" />
            },
        )}
        {state(
            "chips-highlighted",
            view! {
                <Chips
                    items=vec![text("Chest"), text("Triceps"), text("Shoulders")]
                    label="Muscles"
                    highlighted=vec![text("Chest")]
                    highlight_label="primary"
                />
            },
        )}
        {state(
            "chips-highlighted-built-in",
            view! {
                <Chips
                    items=vec![text("Back"), text("Biceps"), text("Forearms")]
                    highlighted=vec![text("Back"), text("Biceps")]
                />
            },
        )}
        {state(
            "disclosure-count-label",
            view! {
                <Disclosure title="Filters" count=filters count_label=count_label>
                    <p>"Per serving."</p>
                </Disclosure>
                <Button label="Add a filter" id="add-filter" on_click=add_filter />
                <Button label="Clear filters" id="clear-filters" on_click=clear_filters />
            },
        )}
    }
    .into_any()
}

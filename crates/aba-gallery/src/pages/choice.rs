//! The gallery pages of
//! 0.5.0 states (buttons, chips, badge, star rating, radio group, progress and meter, the new icons): `pages(area)` returns the pages this file adds to
//! `area` (`/<area>/<slug>`, a slug unique in its area), every state in a [`state`](super::state)
//! section, as `widgets.rs` (frozen) does for 0.4. `mod.rs` appends them to the area's own pages.
//!
//! The new icons need no page here: `/existing/icons` lists `Icon::ALL`. A state that is the
//! example of a fixture (tests/contract/widgets/) keeps the fixture's name and texts, so the
//! browser tests compare the live markup with it.

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Widgets => vec![
            PageDef {
                slug: "choice-buttons",
                title: "Buttons: names, tooltips, link clicks",
                about: "0.5.0: a button and a link with a longer name than their text and a tooltip; a link that runs an action before it goes.",
                frame: Frame::Gallery,
                view: buttons,
            },
            PageDef {
                slug: "choice-chips",
                title: "Chips with a label and option states, badge tooltip",
                about: "0.5.0: a visible legend, disabled, marked and described options; a badge with a tooltip.",
                frame: Frame::Gallery,
                view: chips,
            },
            PageDef {
                slug: "choice-rating-radio",
                title: "Clearable rating, radio row",
                about: "0.5.0: a rating the chosen star takes back; short choices side by side. 0.5.2: an option read in its own words, quiet when chosen.",
                frame: Frame::Gallery,
                view: rating_radio,
            },
            PageDef {
                slug: "choice-progress",
                title: "Progress tones, thin, hidden, live",
                about: "0.5.0: warn and neutral tones, a thin bar, a hidden label, a decorative bar, a label read out.",
                frame: Frame::Gallery,
                view: progress,
            },
            PageDef {
                slug: "buttons-v070",
                title: "Buttons: icon signal, own face; segmented data and disabled options",
                about: "0.7.0: one pause and resume button whose icon and text follow its state; a pressed toggle whose face is the app's own content; a segmented control whose options are data and whose single options are switched off.",
                frame: Frame::Gallery,
                view: buttons_v070,
            },
        ],
        _ => Vec::new(),
    }
}

fn text(s: &str) -> String {
    s.to_string()
}

// ---- buttons ---------------------------------------------------------------------------------

fn buttons() -> AnyView {
    let link_clicks = RwSignal::new(0_u32);
    let sheet_open = RwSignal::new(true);
    let on_link = Callback::new(move |()| {
        link_clicks.update(|n| *n += 1);
        sheet_open.set(false);
    });
    view! {
        {state(
            "button-named",
            view! {
                <Button label="Replace" aria_label="Replace Tomato soup" title="Put another dish here" />
            },
        )}
        {state(
            "button-named-same",
            view! { <Button label="Replace" aria_label="Replace" kind=ButtonKind::Primary /> },
        )}
        {state(
            "link-button-named",
            view! {
                <LinkButton
                    href="/goals/3"
                    label="Open"
                    kind=ButtonKind::Ghost
                    aria_label="Open Run a 10k"
                    title="The goal's page"
                />
            },
        )}
        {state(
            "link-button-on-click",
            view! {
                <p id="sheet-state" class="muted">
                    {move || if sheet_open.get() { "sheet open" } else { "sheet closed" }}
                </p>
                <LinkButton
                    href="#link-target"
                    label="To the plan"
                    kind=ButtonKind::Primary
                    icon=Icon::ChevronRight
                    on_click=on_link
                    id="to-plan"
                />
                <p id="link-clicks" class="muted">{move || link_clicks.get()}</p>
                <p id="link-target">"The plan."</p>
            },
        )}
    }
    .into_any()
}

// ---- chips and badge -------------------------------------------------------------------------

fn chips() -> AnyView {
    let powders = RwSignal::new(vec![text("whey"), text("pea")]);
    let kind = RwSignal::new(text("note"));
    let many_on = RwSignal::new(vec![text("c1")]);
    let options = vec![
        (text("whey"), text("Whey")),
        (text("pea"), text("Pea")),
        (text("oat"), text("Oat")),
    ];
    let many: Vec<(String, String)> = (1..=9)
        .map(|n| (format!("c{n}"), format!("Choice number {n}")))
        .collect();
    view! {
        {state(
            "chips-check-options",
            view! {
                <CheckChips
                    label="Powders"
                    name="powder"
                    options=options
                    bind=powders
                    show_label=true
                    option_disabled=Callback::new(|v: String| v == "pea")
                    option_class=Callback::new(|v: String| {
                        if v == "oat" { text("struck") } else { String::new() }
                    })
                    option_title=Callback::new(|v: String| match v.as_str() {
                        "whey" => text("Milk protein"),
                        "pea" => text("Set by the variant"),
                        _ => String::new(),
                    })
                />
                <p id="powders-chosen" class="muted">
                    {move || powders.get().join(",")}
                </p>
            },
        )}
        {state(
            "chips-radio-options",
            view! {
                <RadioChips
                    label="Kind"
                    name="kind"
                    options=vec![
                        (text("note"), text("Note")),
                        (text("tip"), text("Tip")),
                        (text("photo"), text("Photo")),
                    ]
                    bind=kind
                    show_label=true
                    option_disabled=Callback::new(|v: String| v == "tip")
                    option_title=Callback::new(|v: String| {
                        if v == "tip" { text("Only for your own recipes") } else { String::new() }
                    })
                />
                <p id="kind-chosen" class="muted">
                    {move || kind.get()}
                </p>
            },
        )}
        {state(
            "chips-shown-label-many",
            view! {
                <CheckChips
                    label="A legend long enough to wrap onto a second line on a small phone"
                    options=many
                    bind=many_on
                    show_label=true
                    option_disabled=Callback::new(|v: String| v == "c3" || v == "c7")
                />
            },
        )}
        {state(
            "badge-title",
            view! { <Badge kind=BadgeKind::Info title="Score from 0 to 100">"72"</Badge> },
        )}
    }
    .into_any()
}

// ---- rating and radio row --------------------------------------------------------------------

fn scale() -> Vec<RadioOption<u8>> {
    vec![
        RadioOption::new(1, "1").hint("low"),
        RadioOption::new(2, "2"),
        RadioOption::new(3, "3"),
        RadioOption::new(4, "4"),
        RadioOption::new(5, "5").hint("high"),
    ]
}

/// Six choices, the first without a value, with a German hint at each end: the row form's
/// tightest case.
fn six() -> Vec<RadioOption<String>> {
    vec![
        RadioOption::new(String::new(), "–"),
        RadioOption::new(text("1"), "1").hint("niedrig"),
        RadioOption::new(text("2"), "2"),
        RadioOption::new(text("3"), "3"),
        RadioOption::new(text("4"), "4"),
        RadioOption::new(text("5"), "5").hint("hoch"),
    ]
}

/// Six choices with a hint longer than a sixth of a phone's card is wide (0.5.1): the word stays
/// whole and its card takes the room it needs, the others share the rest.
fn six_long() -> Vec<RadioOption<u8>> {
    vec![
        RadioOption::new(1, "1").hint("mies"),
        RadioOption::new(2, "2"),
        RadioOption::new(3, "3"),
        RadioOption::new(4, "4"),
        RadioOption::new(5, "5"),
        RadioOption::new(6, "6").hint("großartig"),
    ]
}

/// Six choices, each with a long hint: together wider than a phone's card (0.5.1's last resort,
/// the row wraps onto a second line, every word whole).
fn six_wrap() -> Vec<RadioOption<u8>> {
    [
        "furchtbar",
        "schlecht",
        "mittelmäßig",
        "ordentlich",
        "großartig",
        "fantastisch",
    ]
    .into_iter()
    .zip(1_u8..)
    .map(|(hint, n)| RadioOption::new(n, n.to_string()).hint(hint))
    .collect()
}

fn rating_radio() -> AnyView {
    let dish = RwSignal::new(2_u8);
    let mood = RwSignal::new(3_u8);
    let sleep = RwSignal::new(String::new());
    let sleep_card = RwSignal::new(text("1"));
    let done = RwSignal::new(text("yes"));
    let day = RwSignal::new(6_u8);
    let week = RwSignal::new(3_u8);
    let sleep_quiet = RwSignal::new(String::new());
    let plan_quiet = RwSignal::new(String::new());
    view! {
        {state(
            "star-rating-clearable",
            view! {
                <StarRating bind=dish name="dish" max=3 clearable=true />
                <p id="dish-chosen" class="muted">
                    {move || dish.get()}
                </p>
            },
        )}
        {state(
            "radio-group-row",
            view! {
                <RadioGroup label="Mood" name="mood" bind=mood row=true options=scale() />
                <p id="mood-chosen" class="muted">
                    {move || mood.get()}
                </p>
            },
        )}
        {state(
            "radio-group-row-six",
            view! {
                <RadioGroup
                    label="Sleep, the longest legend of the page so that it wraps on a phone"
                    name="sleep"
                    bind=sleep
                    row=true
                    options=six()
                />
            },
        )}
        {state(
            "radio-group-row-card",
            view! {
                <div class="card">
                    <RadioGroup label="Sleep" name="sleep-card" bind=sleep_card row=true options=six() />
                </div>
            },
        )}
        {state(
            "radio-group-row-long",
            view! {
                <div class="card">
                    <RadioGroup label="Day" name="day" bind=day row=true options=six_long() />
                </div>
            },
        )}
        {state(
            "radio-group-row-wrap",
            view! {
                <div class="card">
                    <RadioGroup label="Week" name="week" bind=week row=true options=six_wrap() />
                </div>
            },
        )}
        {state(
            "radio-group-row-words",
            view! {
                <RadioGroup
                    label="Done today"
                    bind=done
                    row=true
                    options=vec![
                        RadioOption::new(text("yes"), "Yes"),
                        RadioOption::new(text("no"), "No"),
                        RadioOption::new(text("part"), "Partly"),
                    ]
                />
            },
        )}
        // 0.5.2: "–" (no entry) is read as "no entry" and quiet when chosen; "3" carries the
        // app's class. The same states as the maud page /maud/patch-radio-quiet.
        {state(
            "radio-group-quiet",
            view! {
                <RadioGroup
                    label="Sleep"
                    name="sleep-quiet"
                    bind=sleep_quiet
                    row=true
                    options=quiet_scale()
                    option_spoken=Callback::new(|v: String| {
                        if v.is_empty() { text("no entry") } else { String::new() }
                    })
                    option_quiet=Callback::new(|v: String| v.is_empty())
                    option_class=Callback::new(|v: String| {
                        if v == "3" { text("marked") } else { String::new() }
                    })
                />
                <p id="sleep-quiet-chosen" class="muted">
                    {move || sleep_quiet.get()}
                </p>
            },
        )}
        {state(
            "radio-group-quiet-stacked",
            view! {
                <RadioGroup
                    label="Plan"
                    name="plan-quiet"
                    bind=plan_quiet
                    options=vec![
                        RadioOption::new(String::new(), "None yet"),
                        RadioOption::new(text("light"), "Light").hint("Three days a week"),
                    ]
                    option_spoken=Callback::new(|v: String| {
                        if v.is_empty() { text("No plan chosen yet") } else { String::new() }
                    })
                    option_quiet=Callback::new(|v: String| v.is_empty())
                />
            },
        )}
    }
    .into_any()
}

/// "–" (no entry) and 1 to 5 with its ends as hints (0.5.2's quiet option).
fn quiet_scale() -> Vec<RadioOption<String>> {
    vec![
        RadioOption::new(String::new(), "–"),
        RadioOption::new(text("1"), "1").hint("low"),
        RadioOption::new(text("2"), "2"),
        RadioOption::new(text("3"), "3"),
        RadioOption::new(text("4"), "4"),
        RadioOption::new(text("5"), "5").hint("high"),
    ]
}

// ---- progress and meter ----------------------------------------------------------------------

#[derive(Clone)]
struct Nutrient {
    name: &'static str,
    grams: f64,
}

fn nutrient_columns() -> Vec<Column<Nutrient>> {
    vec![
        Column::text("Nutrient", |n: &Nutrient| n.name.to_string()),
        Column::new("Of the day's need", |n: &Nutrient| {
            let (name, grams) = (n.name, n.grams);
            view! {
                <Meter
                    label=name
                    value=grams
                    max=120.0
                    value_text=format!("{grams} g")
                    hide_label=true
                />
            }
            .into_any()
        }),
    ]
}

fn progress() -> AnyView {
    let done = RwSignal::new(3_u32);
    let total = 11_u32;
    let label = Signal::derive(move || format!("{} of {total} done", done.get()));
    let check_one = Callback::new(move |()| done.update(|n| *n = (*n + 1).min(total)));
    view! {
        {state(
            "progress-warn",
            view! {
                <ProgressBar
                    label="Time"
                    value=30.0
                    max=30.0
                    value_text="Target passed"
                    tone=ProgressTone::Warn
                />
            },
        )}
        {state(
            "progress-thin",
            view! {
                <ProgressBar
                    label="Time"
                    value=12.0
                    max=30.0
                    value_text="Day 12 of 30"
                    tone=ProgressTone::Neutral
                    thin=true
                />
            },
        )}
        {state(
            "progress-tones",
            view! {
                <ProgressBar label="Work" value=40.0 value_text="40 %" />
                <ProgressBar label="Time" value=60.0 value_text="60 %" tone=ProgressTone::Neutral thin=true />
                <ProgressBar label="Late" value=80.0 value_text="80 %" tone=ProgressTone::Warn thin=true />
            },
        )}
        {state(
            "progress-decorative",
            view! {
                <a href="#goal-3" id="goal-link">
                    <span>"Run a 10k: 2 of 5 milestones"</span>
                    <ProgressBar
                        label="Milestones"
                        value=2.0
                        max=5.0
                        value_text="2 of 5"
                        decorative=true
                    />
                </a>
            },
        )}
        {state(
            "progress-announced",
            view! {
                <ProgressBar
                    label=label
                    value=Signal::derive(move || Some(f64::from(done.get())))
                    max=f64::from(total)
                    value_text=Signal::derive(move || format!("{} of {total}", done.get()))
                    announce=true
                />
                <Button label="Check one off" id="check-one" on_click=check_one />
            },
        )}
        {state(
            "meter-hidden-label",
            view! {
                <Meter label="Protein" value=62.0 max=120.0 value_text="62 g" hide_label=true />
            },
        )}
        {state(
            "meter-hidden-label-table",
            view! {
                <DataTable
                    caption="Nutrients"
                    columns=nutrient_columns()
                    rows=vec![
                        Nutrient { name: "Protein", grams: 62.0 },
                        Nutrient { name: "Fat", grams: 41.0 },
                    ]
                />
            },
        )}
    }
    .into_any()
}

// ---- 0.7.0: icon signal, own face, segmented data ----------------------------------------------

/// The poses of the face demo: the face is an icon (the app's thumbnail in real life).
const POSES: [(&str, Icon); 3] = [
    ("Squat", Icon::ArrowDown),
    ("Lunge", Icon::ChevronRight),
    ("Plank", Icon::Minus),
];

fn buttons_v070() -> AnyView {
    // One toggle: the icon and the text follow `paused`.
    let paused = RwSignal::new(false);
    let toggles = RwSignal::new(0_u32);
    let toggle = Callback::new(move |()| {
        paused.update(|p| *p = !*p);
        toggles.update(|n| *n += 1);
    });
    let pause_icon = Signal::derive(move || {
        if paused.get() {
            Icon::Play
        } else {
            Icon::Pause
        }
    });
    let pause_text = Signal::derive(move || text(if paused.get() { "Resume" } else { "Pause" }));

    // A pressed toggle whose face is the app's own content.
    let pose = RwSignal::new(0_usize);
    let poses = POSES
        .into_iter()
        .enumerate()
        .map(|(index, (name, face))| {
            view! {
                <Button
                    label=name
                    pressed=Signal::derive(move || pose.get() == index)
                    on_click=Callback::new(move |()| pose.set(index))
                >
                    {icon(face)}
                    <span data-face-text>{name}</span>
                </Button>
            }
        })
        .collect_view();

    // A segmented control whose options are data: a list that grows, single options switched off.
    let range = RwSignal::new(7_u16);
    let ranges = RwSignal::new(vec![
        (1_u16, Signal::stored(text("Day"))),
        (7, Signal::stored(text("Week"))),
        (30, Signal::stored(text("Month"))),
    ]);
    let no_data = RwSignal::new(true);
    let changes = RwSignal::new(Vec::<String>::new());
    let add_year = Callback::new(move |()| {
        ranges.update(|options| {
            if options.len() == 3 {
                options.push((365, Signal::stored(text("Year"))));
            }
        });
    });
    view! {
        {state(
            "pause-toggle",
            view! {
                <div class="btn-row">
                    <Button label=pause_text icon=pause_icon on_click=toggle />
                    <IconButton icon=pause_icon label=pause_text on_click=toggle />
                </div>
                <p data-count>{move || toggles.get()}</p>
            },
        )}
        {state(
            "pose-face",
            view! {
                <div class="btn-row" role="group" aria-label="Pose">
                    {poses}
                </div>
                <p data-chosen>{move || POSES[pose.get()].0}</p>
            },
        )}
        {state(
            "segmented-data",
            view! {
                <Segmented
                    label="Range"
                    options=ranges
                    value=range
                    option_disabled=Callback::new(move |r: u16| r == 30 && no_data.get())
                    on_change=Callback::new(move |r: u16| {
                        changes.update(|c| c.push(r.to_string()));
                    })
                />
                <div class="btn-row">
                    <Button label="Add a year" on_click=add_year />
                    <Button
                        label="Month has data"
                        pressed=Signal::derive(move || !no_data.get())
                        on_click=Callback::new(move |()| no_data.update(|d| *d = !*d))
                    />
                </div>
                <p data-chosen>{move || range.get()}</p>
                <p data-changes>{move || changes.get().join(",")}</p>
            },
        )}
    }
    .into_any()
}

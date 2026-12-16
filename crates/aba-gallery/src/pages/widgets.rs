//! The gallery pages of the new widgets: one page per group (buttons,
//! progress, chips, disclosure, empty state and notice, card head and rows and tiles, avatar and
//! image, slider and radio group, rating, badge, table), every state in a `state` section.
//!
//! Most states are the examples of the markup contract (tests/contract/widgets/): the browser
//! tests compare what the browser holds with the fixture, so a state keeps its fixture's name
//! and texts. The other states are the live ones (a click, a key) and the edge cases (a long
//! word, no rows, a picture that fails).

use std::cmp::Ordering;
use std::time::Duration;

use aba_ui::*;
use leptos::prelude::*;

use super::{Frame, PageDef, state};

pub fn pages() -> Vec<PageDef> {
    vec![
        PageDef {
            slug: "buttons",
            title: "Buttons",
            about: "Button, icon button, link button: kinds, sizes, busy, toggle.",
            frame: Frame::Gallery,
            view: buttons,
        },
        PageDef {
            slug: "progress",
            title: "Progress and meter",
            about: "A progress bar with and without a value, a meter with its ranges.",
            frame: Frame::Gallery,
            view: progress,
        },
        PageDef {
            slug: "chips",
            title: "Chips",
            about: "Static, checkbox, radio, link and removable chips.",
            frame: Frame::Gallery,
            view: chips,
        },
        PageDef {
            slug: "disclosure",
            title: "Disclosure",
            about: "A native details with its summary: closed, open, with a count.",
            frame: Frame::Gallery,
            view: disclosure,
        },
        PageDef {
            slug: "empty-notice",
            title: "Empty state and notice",
            about: "What a list says when it is empty; inline notes of four kinds.",
            frame: Frame::Gallery,
            view: empty_notice,
        },
        PageDef {
            slug: "card-rows-tiles",
            title: "Card head, rows and tiles",
            about: "A card's heading with an aside, a list of rows, a grid of tiles.",
            frame: Frame::Gallery,
            view: card_rows_tiles,
        },
        PageDef {
            slug: "avatar-image",
            title: "Avatar and image",
            about: "Initials or a picture; an image that shows a frame when it fails.",
            frame: Frame::Gallery,
            view: avatar_image,
        },
        PageDef {
            slug: "slider-radio",
            title: "Slider and radio group",
            about: "A slider with its value, large radio choices with hints.",
            frame: Frame::Gallery,
            view: slider_radio,
        },
        PageDef {
            slug: "rating",
            title: "Rating and heart",
            about: "Editable and shown stars, the favourite heart.",
            frame: Frame::Gallery,
            view: rating,
        },
        PageDef {
            slug: "badge",
            title: "Badges",
            about: "A short status word in five kinds, with an icon, in a row.",
            frame: Frame::Gallery,
            view: badges,
        },
        PageDef {
            slug: "files",
            title: "Files and day groups",
            about: "FileDrop (bytes, several files, a size limit, busy), FileButton, a download of bytes, rows grouped under day headings.",
            frame: Frame::Gallery,
            view: files,
        },
        PageDef {
            slug: "browse",
            title: "Browse widgets: icon chips and the fallback icon",
            about: "Choosing chips with an icon, or only an icon (44 px squares), and the icon of a picture that failed (0.8.0).",
            frame: Frame::Gallery,
            view: browse,
        },
        PageDef {
            slug: "scroll-more",
            title: "ScrollMore",
            about: "The end of a long list that loads the next page by itself, with its quiet button (0.8.0).",
            frame: Frame::Gallery,
            view: scroll_more,
        },
        PageDef {
            slug: "scroll-more-short",
            title: "ScrollMore on a short page",
            about: "Pages too short to push the end out of view: it asks again until the screen is full (0.8.0).",
            frame: Frame::Gallery,
            view: scroll_more_short,
        },
        PageDef {
            slug: "tips",
            title: "Tooltip, facts and row tone",
            about: "A tip on text and on a control (hover, focus, tap), a row of short facts, tinted rows (0.8.0).",
            frame: Frame::Gallery,
            view: tips,
        },
        PageDef {
            slug: "table",
            title: "Data table",
            about: "A table with numeric and sortable columns, no rows, many columns.",
            frame: Frame::Gallery,
            view: table,
        },
    ]
}

/// A picture that loads: an inline SVG as a `data:` URL (the CSP allows `data:` images).
const PICTURE: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='320' height='240' viewBox='0 0 320 240'%3E%3Crect width='320' height='240' fill='%23c9d8c5'/%3E%3Ccircle cx='160' cy='120' r='64' fill='%23d98f2b'/%3E%3C/svg%3E";

/// A picture that cannot be decoded: the browser fires the image's `error` event.
const BROKEN_PICTURE: &str = "data:image/png;base64,AAAA";

// ---- buttons ---------------------------------------------------------------------------------

fn buttons() -> AnyView {
    let clicks = RwSignal::new(0_u32);
    let bold = RwSignal::new(true);
    let toggled = RwSignal::new(false);
    let saving = RwSignal::new(false);
    let submitted = RwSignal::new(0_u32);
    let count = Callback::new(move |()| clicks.update(|n| *n += 1));
    let save = Callback::new(move |()| {
        saving.set(true);
        set_timeout(move || saving.set(false), Duration::from_millis(1500));
    });
    view! {
        {state("button", view! { <Button label="Cancel" on_click=count /> })}
        {state("click-count", view! { <p id="clicks">{move || clicks.get()}</p> })}
        {state(
            "button-primary-icon",
            view! { <Button label="Save" kind=ButtonKind::Primary icon=Icon::Check on_click=count /> },
        )}
        {state(
            "button-busy",
            view! { <Button label="Save" kind=ButtonKind::Primary icon=Icon::Check busy=true on_click=count /> },
        )}
        {state(
            "button-busy-live",
            view! {
                <Button
                    label="Save"
                    kind=ButtonKind::Primary
                    icon=Icon::Check
                    busy=saving
                    on_click=save
                    id="save-live"
                />
            },
        )}
        {state(
            "button-submit-danger",
            view! {
                <form on:submit=move |ev| {
                    ev.prevent_default();
                    submitted.update(|n| *n += 1);
                }>
                    <Button label="Delete" kind=ButtonKind::Danger icon=Icon::Trash submit=true />
                    <p id="submitted" class="muted">
                        {move || submitted.get()}
                    </p>
                </form>
            },
        )}
        {state(
            "button-pressed",
            view! {
                <Button
                    label="Bold"
                    pressed=bold
                    on_click=Callback::new(move |()| bold.update(|on| *on = !*on))
                />
            },
        )}
        {state(
            "button-toggle-off",
            view! {
                <Button
                    label="Italic"
                    pressed=toggled
                    on_click=Callback::new(move |()| toggled.update(|on| *on = !*on))
                />
            },
        )}
        {state(
            "kinds",
            view! {
                <div class="btn-row">
                    <Button label="Default" />
                    <Button label="Primary" kind=ButtonKind::Primary />
                    <Button label="Danger" kind=ButtonKind::Danger />
                    <Button label="Ghost" kind=ButtonKind::Ghost />
                    <Button label="Danger text" kind=ButtonKind::DangerText />
                </div>
            },
        )}
        {state(
            "disabled",
            view! {
                <div class="btn-row">
                    <Button label="Default" disabled=true />
                    <Button label="Primary" kind=ButtonKind::Primary disabled=true />
                    <Button label="Danger" kind=ButtonKind::Danger disabled=true />
                </div>
            },
        )}
        {state(
            "big",
            view! { <Button label="Save the whole plan" kind=ButtonKind::Primary size=ButtonSize::Big /> },
        )}
        {state(
            "long-label",
            view! {
                <div class="btn-row">
                    <Button label="A button whose label is a good deal longer than the screen is wide on a small phone" />
                </div>
            },
        )}
        {state(
            "big-link-long-label",
            view! {
                <LinkButton
                    href="/widgets/buttons"
                    label="Go on with the next question of the practice exam"
                    kind=ButtonKind::Primary
                    size=ButtonSize::Big
                />
            },
        )}
        {state(
            "icon-button",
            view! {
                <div class="btn-row">
                    <IconButton icon=Icon::Edit label="Edit" on_click=count />
                    <IconButton icon=Icon::Trash label="Delete" disabled=true />
                    <IconButton icon=Icon::Heart label="Like" pressed=true />
                </div>
            },
        )}
        {state(
            "link-button",
            view! {
                <div class="btn-row">
                    <LinkButton
                        href="/recipes"
                        label="All recipes"
                        kind=ButtonKind::Ghost
                        icon=Icon::ChevronRight
                    />
                    <LinkButton href="/widgets/buttons" label="Open" kind=ButtonKind::Primary />
                    <LinkButton href="https://example.org/" label="Docs" external=true icon=Icon::External />
                </div>
            },
        )}
    }
    .into_any()
}

// ---- progress and meter ----------------------------------------------------------------------

/// A topic of the progress table: its name and how far it is.
#[derive(Clone)]
struct Topic {
    name: &'static str,
    answered: f64,
    done: f64,
}

fn topics() -> Vec<Topic> {
    vec![
        Topic {
            name: "Statements and decisions",
            answered: 62.0,
            done: 40.0,
        },
        Topic {
            name: "Boundaries",
            answered: 15.0,
            done: 90.0,
        },
    ]
}

/// A meter and a progress bar in cells of a data table, beside a text column.
fn progress_columns() -> Vec<Column<Topic>> {
    vec![
        Column::text("Topic", |t: &Topic| t.name.to_string()),
        Column::new("Share", |t: &Topic| {
            let answered = t.answered;
            view! {
                <Meter
                    label="Answered"
                    value=answered
                    low=30.0
                    high=80.0
                    optimum=100.0
                    value_text=format!("{answered} %")
                />
            }
            .into_any()
        }),
        Column::new("Progress", |t: &Topic| {
            let done = t.done;
            view! { <ProgressBar label="Done" value=done /> }.into_any()
        }),
    ]
}

fn progress() -> AnyView {
    let done = RwSignal::new(30.0_f64);
    view! {
        {state("progress", view! { <ProgressBar label="Upload" value=30.0 /> })}
        {state("progress-indeterminate", view! { <ProgressBar label="Upload" /> })}
        {state(
            "progress-ends",
            view! {
                <ProgressBar label="Not started" value=0.0 />
                <ProgressBar label="Finished" value=100.0 />
            },
        )}
        {state(
            "progress-own-text",
            view! {
                <ProgressBar label="Words written" value=120.0 max=500.0 value_text="120 of 500" />
            },
        )}
        {state(
            "progress-bar-only",
            view! { <ProgressBar label="Loading the plan" value=55.0 hide_value=true /> },
        )}
        {state(
            "progress-live",
            view! {
                <ProgressBar label="Import" value=done />
                <Button
                    label="More"
                    id="more"
                    on_click=Callback::new(move |()| done.update(|n| *n = (*n + 25.0).min(100.0)))
                />
            },
        )}
        {state(
            "progress-long-label",
            view! {
                <ProgressBar
                    label="A label that is much longer than a phone is wide, to see it wrap above the bar"
                    value=40.0
                />
            },
        )}
        {state(
            "meter",
            view! {
                <Meter
                    label="Protein"
                    value=62.0
                    max=120.0
                    low=40.0
                    high=100.0
                    optimum=80.0
                    value_text="62 g"
                />
            },
        )}
        {state(
            "progress-in-table",
            view! {
                <DataTable caption="Progress per topic" columns=progress_columns() rows=topics() />
            },
        )}
        {state(
            "meter-ranges",
            view! {
                <Meter label="In range" value=80.0 low=40.0 high=100.0 optimum=80.0 value_text="80" />
                <Meter label="Low" value=20.0 low=40.0 high=100.0 optimum=80.0 value_text="20" />
                <Meter label="Too high" value=100.0 low=40.0 high=90.0 optimum=60.0 value_text="100" />
            },
        )}
    }
    .into_any()
}

// ---- chips -----------------------------------------------------------------------------------

fn chips() -> AnyView {
    let diet = RwSignal::new(vec!["veg".to_string()]);
    let sort = RwSignal::new("new".to_string());
    let herbs = RwSignal::new(vec![(1_u32, "Basil".to_string()), (2, "Thyme".to_string())]);
    let three = RwSignal::new(vec![
        (1_u32, "Basil".to_string()),
        (2, "Thyme".to_string()),
        (3, "Sage".to_string()),
    ]);
    let last = RwSignal::new(vec![(1_u32, "Parsley".to_string())]);
    let diets = vec![
        ("veg".to_string(), "Vegetarian".to_string()),
        ("quick".to_string(), "Quick".to_string()),
    ];
    let sorts = vec![
        ("new".to_string(), "Newest".to_string()),
        ("az".to_string(), "A to Z".to_string()),
    ];
    let many: Vec<(String, String)> = (1..=14)
        .map(|n| (format!("t{n}"), format!("Chip number {n}")))
        .collect();
    let remove = move |list: RwSignal<Vec<(u32, String)>>| {
        Callback::new(move |id: u32| list.update(|items| items.retain(|(i, _)| *i != id)))
    };
    view! {
        {state(
            "chips-static",
            view! { <Chips items=vec!["Basil".to_string(), "Thyme".to_string()] /> },
        )}
        {state(
            "chips-check",
            view! {
                <CheckChips label="Diet" name="diet" options=diets.clone() bind=diet />
                <p id="diet-chosen" class="muted">
                    {move || diet.get().join(",")}
                </p>
            },
        )}
        {state(
            "chips-check-many",
            view! {
                <CheckChips
                    label="Many"
                    options=many.clone()
                    bind=RwSignal::new(vec!["t2".to_string(), "t9".to_string()])
                />
            },
        )}
        {state(
            "chips-check-disabled",
            view! {
                <CheckChips
                    label="Disabled"
                    options=diets.clone()
                    bind=RwSignal::new(vec!["quick".to_string()])
                    disabled=true
                />
            },
        )}
        {state(
            "chips-radio",
            view! {
                <RadioChips label="Sort" name="sort" options=sorts.clone() bind=sort />
                <p id="sort-chosen" class="muted">
                    {move || sort.get()}
                </p>
            },
        )}
        {state(
            "chips-link",
            view! {
                <LinkChips
                    label="Categories"
                    current="/c/soup"
                    items=vec![
                        ("/c/soup".to_string(), "Soup".to_string()),
                        ("/c/bread".to_string(), "Bread".to_string()),
                    ]
                />
            },
        )}
        {state(
            "chips-removable",
            view! { <RemovableChips items=herbs on_remove=remove(herbs) /> },
        )}
        {state(
            "chips-removable-focus",
            view! { <RemovableChips items=three on_remove=remove(three) label="Herbs" /> },
        )}
        {state(
            "chips-removable-last",
            view! {
                <RemovableChips items=last on_remove=remove(last) empty_focus="add-herb" />
                <Button label="Add herb" id="add-herb" />
            },
        )}
    }
    .into_any()
}

// ---- disclosure ------------------------------------------------------------------------------

fn disclosure() -> AnyView {
    let toggles = RwSignal::new(0_u32);
    let opened_toggles = RwSignal::new(0_u32);
    view! {
        {state(
            "disclosure",
            view! {
                <Disclosure title="Nutrition">
                    <p>"Per serving."</p>
                </Disclosure>
            },
        )}
        {state(
            "disclosure-open",
            view! {
                <Disclosure title="Nutrition" open=true>
                    <p>"Per serving."</p>
                </Disclosure>
            },
        )}
        {state(
            "disclosure-count",
            view! {
                <Disclosure
                    title="Sets"
                    count=3_u32
                    on_toggle=Callback::new(move |_| toggles.update(|n| *n += 1))
                >
                    <RowList label="Sets">
                        <Row title="Set 1" value="12 x 40 kg" />
                        <Row title="Set 2" value="10 x 42.5 kg" />
                        <Row title="Set 3" value="8 x 45 kg" />
                    </RowList>
                </Disclosure>
                <p id="toggles" class="muted">
                    {move || toggles.get()}
                </p>
            },
        )}
        {state(
            "disclosure-open-count",
            view! {
                <Disclosure
                    title="Starts open"
                    open=true
                    on_toggle=Callback::new(move |_| opened_toggles.update(|n| *n += 1))
                >
                    <p>"The app hears of a change, not of the start."</p>
                </Disclosure>
                <p id="opened-toggles" class="muted">
                    {move || opened_toggles.get()}
                </p>
            },
        )}
        {state(
            "disclosure-long",
            view! {
                <Disclosure
                    title="A title that is longer than a phone is wide, so that it has to wrap beside its chevron"
                    open=true
                >
                    <p>
                        "Averyveryveryverylongwordwithoutanyspacetoseehowthebodybreaksittofitthescreen and some more text after it."
                    </p>
                </Disclosure>
            },
        )}
    }
    .into_any()
}

// ---- empty state and notice ------------------------------------------------------------------

fn empty_notice() -> AnyView {
    let dismissed = RwSignal::new(false);
    view! {
        {state(
            "empty-state",
            view! {
                <EmptyState
                    icon=Icon::Book
                    title="No recipes yet"
                    text="Add the first one with the plus."
                >
                    <LinkButton
                        href="/new"
                        label="Add a recipe"
                        kind=ButtonKind::Primary
                        icon=Icon::Plus
                    />
                </EmptyState>
            },
        )}
        {state("empty-title-only", view! { <EmptyState title="Nothing here" /> })}
        {state(
            "notice-kinds",
            view! {
                <Notice kind=NoticeKind::Info title="Did you know" text="Notes sit in the page, not over it." />
                <Notice kind=NoticeKind::Ok text="Saved to this device." />
                <Notice kind=NoticeKind::Warn text="The copy on this device is older than the one online." />
                <Notice kind=NoticeKind::Error text="Not saved." />
            },
        )}
        {state(
            "notice-warn",
            view! {
                <Notice
                    kind=NoticeKind::Warn
                    title="Offline copy"
                    text="Changes are kept on this device."
                    actions=|| view! { <Button label="Reload" /> }
                />
            },
        )}
        {state(
            "notice-error-announced",
            view! { <Notice kind=NoticeKind::Error text="Not saved." announce=true /> },
        )}
        {state(
            "notice-ok-announced",
            view! { <Notice kind=NoticeKind::Ok text="Saved." announce=true /> },
        )}
        {state(
            "notice-live",
            view! {
                <Button
                    label="Show a notice"
                    id="show-notice"
                    on_click=Callback::new(move |()| dismissed.set(false))
                />
                <div id="notice-slot">
                    {move || {
                        (!dismissed.get())
                            .then(|| {
                                view! {
                                    <Notice
                                        kind=NoticeKind::Error
                                        text="The plan could not be sent."
                                        announce=true
                                        actions=move || {
                                            view! {
                                                <Button
                                                    label="Dismiss"
                                                    on_click=Callback::new(move |()| dismissed.set(true))
                                                />
                                            }
                                        }
                                    />
                                }
                            })
                    }}
                </div>
            },
        )}
        {state(
            "notice-long",
            view! {
                <Notice
                    kind=NoticeKind::Warn
                    title="A title that is rather long for such a small place"
                    text="Averyveryveryverylongwordwithoutanyspacetoseehowthenoticebreaksittofitthescreen"
                    actions=|| view! {
                        <Button label="Reload" />
                        <Button label="Keep working" kind=ButtonKind::Ghost />
                    }
                />
            },
        )}
    }
    .into_any()
}

// ---- card head, rows, tiles ------------------------------------------------------------------

fn card_rows_tiles() -> AnyView {
    view! {
        {state(
            "card-head",
            view! {
                <div class="card">
                    <CardHead title="Today">
                        <a href="/tasks">"All"</a>
                    </CardHead>
                    <p>"The card's content."</p>
                </div>
            },
        )}
        {state(
            "card-head-variants",
            view! {
                <div class="card">
                    <CardHead title="With a badge">
                        <Badge kind=BadgeKind::Ok icon=Icon::Check>
                            "Done"
                        </Badge>
                    </CardHead>
                    <CardHead title="Third level" level=3 />
                    <CardHead title="A heading so long that it has to wrap onto several lines beside its link on a small phone">
                        <a href="/tasks">"See everything"</a>
                    </CardHead>
                    <CardHead title="With a link button">
                        <LinkButton href="/widgets/buttons" label="Open all" />
                    </CardHead>
                </div>
            },
        )}
        {state(
            "row-list",
            view! {
                <RowList>
                    <Row title="Push-ups" meta="3 sets" value="45" />
                    <Row title="Plank" value="2:00" />
                </RowList>
            },
        )}
        {state(
            "row-list-variants",
            view! {
                <RowList label="More rows">
                    <Row title="A linked title" href="/widgets/card-rows-tiles" meta="Opens a page" value="12" />
                    <Row
                        title="A title with a very long word Averyveryveryverylongwordwithoutanyspace"
                        meta="and a second line that is long as well, to see how it wraps beside the number"
                        value="1,234.5 kg"
                    />
                    <Row title="With a button at the end" value="3">
                        <IconButton icon=Icon::Trash label="Delete the row" />
                    </Row>
                </RowList>
            },
        )}
        {state(
            "row-long-value",
            view! {
                <RowList label="Rows with long values">
                    <Row title="Warm-up" value="10 minutes of easy cycling, then mobility" />
                    <Row title="Squats" meta="Main lift" value="5 x 5 at 80 kg, rest 3 minutes" />
                </RowList>
            },
        )}
        {state(
            "card-rows-heading",
            view! {
                <div class="card">
                    <CardHead title="Today" />
                    <RowList label="Warm-up">
                        <Row title="Rowing" value="5 min" />
                        <Row title="Stretching" value="5 min" />
                    </RowList>
                    <h3>"Exercises"</h3>
                    <dl class="kv">
                        <div>
                            <dt>"Sets"</dt>
                            <dd>"12"</dd>
                        </div>
                        <div>
                            <dt>"Time"</dt>
                            <dd>"45 min"</dd>
                        </div>
                    </dl>
                    <h3>"Notes"</h3>
                    <p>"A heading after a list keeps its distance from the last row."</p>
                </div>
            },
        )}
        {state(
            "tiles",
            view! {
                <Tiles>
                    <Tile name="Day" about="Tasks and goals" href="/day" />
                    <Tile name="Books" about="Planned" planned=true />
                </Tiles>
            },
        )}
        {state(
            "tiles-many",
            view! {
                <Tiles label="Many apps">
                    <Tile name="Kitchen" about="Recipes and the week" href="/kitchen" />
                    <Tile name="Workout" about="Sessions and plans" href="/workout" />
                    <Tile name="Learn" about="Quizzes" href="/learn" />
                    <Tile name="A name that is rather long" about="And a line that is longer than the tile is wide" href="/long" />
                    <Tile name="Gems" about="Planned" planned=true />
                </Tiles>
            },
        )}
    }
    .into_any()
}

// ---- avatar and image ------------------------------------------------------------------------

fn avatar_image() -> AnyView {
    let failed = RwSignal::new(true);
    let reported = RwSignal::new(false);
    view! {
        {state("avatar-initials", view! { <Avatar name="Kai Muster" /> })}
        {state("avatar-image", view! { <Avatar name="Kai Muster" src=PICTURE /> })}
        {state(
            "avatar-sizes",
            view! {
                <div class="btn-row">
                    <Avatar name="Kai Muster" size=AvatarSize::Small />
                    <Avatar name="Kai Muster" />
                    <Avatar name="Kai Muster" size=AvatarSize::Large />
                    <Avatar name="Kai Muster" src=PICTURE size=AvatarSize::Large />
                    <Avatar name="Single" decorative=true />
                </div>
            },
        )}
        {state(
            "avatar-broken-picture",
            view! { <Avatar name="Lou Beispiel" src=BROKEN_PICTURE /> },
        )}
        {state(
            "image",
            view! {
                <div class="gallery-frame">
                    <ImageWithFallback src=PICTURE alt="Tomato soup" />
                </div>
            },
        )}
        {state(
            "image-fallback",
            view! {
                <div class="gallery-frame">
                    <ImageWithFallback src=PICTURE alt="Tomato soup" failed=failed />
                </div>
            },
        )}
        {state(
            "image-broken",
            view! {
                <div class="gallery-frame">
                    <ImageWithFallback src=BROKEN_PICTURE alt="Lemon cake" failed=reported />
                </div>
                <p id="image-failed" class="muted">
                    {move || reported.get().to_string()}
                </p>
            },
        )}
    }
    .into_any()
}

// ---- slider and radio group ------------------------------------------------------------------

fn slider_radio() -> AnyView {
    let weight = RwSignal::new(40.0_f64);
    let minutes = RwSignal::new(5.0_f64);
    let level = RwSignal::new(3.0_f64);
    let plan = RwSignal::new("light".to_string());
    let size = RwSignal::new("m".to_string());
    let plans = move || {
        vec![
            RadioOption::new("light".to_string(), "Light").hint("Three days a week"),
            RadioOption::new("full".to_string(), "Full"),
        ]
    };
    view! {
        {state(
            "slider",
            view! { <Slider label="Weight" name="weight" bind=weight step=2.5 unit="kg" /> },
        )}
        {state(
            "slider-format",
            view! {
                <Slider
                    label="Rest"
                    bind=minutes
                    min=0.0
                    max=30.0
                    format=Callback::new(|m: f64| format!("{m} min"))
                    help="Between two sets."
                />
            },
        )}
        {state(
            "slider-plain-and-disabled",
            view! {
                <Slider label="Level" bind=level min=1.0 max=5.0 />
                <Slider label="Locked" bind=RwSignal::new(70.0) disabled=true unit="%" />
            },
        )}
        {state(
            "radio-group",
            view! {
                <RadioGroup label="Plan" name="plan" bind=plan options=plans() />
                <p id="plan-chosen" class="muted">
                    {move || plan.get()}
                </p>
            },
        )}
        {state(
            "radio-group-hidden-label",
            view! {
                <RadioGroup
                    label="Size"
                    bind=size
                    hide_label=true
                    options=vec![
                        RadioOption::new("s".to_string(), "Small"),
                        RadioOption::new("m".to_string(), "Medium").hint("A good deal of text in the hint, to see how a card wraps"),
                        RadioOption::new("l".to_string(), "Large"),
                    ]
                />
            },
        )}
        {state(
            "radio-group-disabled",
            view! {
                <RadioGroup
                    label="Locked plan"
                    bind=RwSignal::new("light".to_string())
                    options=plans()
                    disabled=true
                />
            },
        )}
    }
    .into_any()
}

// ---- rating and heart ------------------------------------------------------------------------

fn rating() -> AnyView {
    let stars = RwSignal::new(3_u8);
    let none = RwSignal::new(0_u8);
    let favourite = RwSignal::new(true);
    let off = RwSignal::new(false);
    view! {
        {state(
            "star-rating",
            view! {
                <StarRating bind=stars name="rating" />
                <p id="stars-chosen" class="muted">
                    {move || stars.get()}
                </p>
            },
        )}
        {state("star-rating-none", view! { <StarRating bind=none label="Your rating" /> })}
        {state(
            "star-rating-readonly",
            view! {
                <Stars value=4_u8 />
                <p>
                    <Stars value=0_u8 />
                    " "
                    <Stars value=5_u8 />
                    " "
                    <Stars value=2_u8 max=3_u8 />
                </p>
            },
        )}
        {state("heart", view! { <Heart bind=favourite /> })}
        {state("heart-off", view! { <Heart bind=off label="Mark as favourite" /> })}
    }
    .into_any()
}

// ---- badges ----------------------------------------------------------------------------------

fn badges() -> AnyView {
    view! {
        {state("badge", view! { <Badge>"New"</Badge> })}
        {state(
            "badge-ok-icon",
            view! {
                <Badge kind=BadgeKind::Ok icon=Icon::Check>
                    "Done"
                </Badge>
            },
        )}
        {state(
            "badge-kinds",
            view! {
                <Badges>
                    <Badge>"Plain"</Badge>
                    <Badge kind=BadgeKind::Ok>"Done"</Badge>
                    <Badge kind=BadgeKind::Warn icon=Icon::Warning>
                        "Late"
                    </Badge>
                    <Badge kind=BadgeKind::Danger>"Over"</Badge>
                    <Badge kind=BadgeKind::Info>"Note"</Badge>
                </Badges>
            },
        )}
        {state(
            "badge-many",
            view! {
                <Badges>
                    {(1..=12)
                        .map(|n| view! { <Badge>{format!("Badge number {n}")}</Badge> })
                        .collect_view()}
                </Badges>
            },
        )}
    }
    .into_any()
}

// ---- table -----------------------------------------------------------------------------------

#[derive(Clone)]
struct Nutrient {
    name: &'static str,
    grams: f64,
}

fn nutrients() -> Vec<Nutrient> {
    vec![
        Nutrient {
            name: "Protein",
            grams: 12.0,
        },
        Nutrient {
            name: "Fat",
            grams: 8.0,
        },
        Nutrient {
            name: "Carbohydrates",
            grams: 31.5,
        },
    ]
}

fn plain_columns() -> Vec<Column<Nutrient>> {
    vec![
        Column::text("Name", |n: &Nutrient| n.name.to_string()),
        Column::text("Per serving", |n: &Nutrient| format!("{} g", n.grams)).numeric(),
    ]
}

fn no_rows() -> Vec<Nutrient> {
    Vec::new()
}

/// Eight columns: wider than a phone, so the frame scrolls.
fn wide_columns() -> Vec<Column<Nutrient>> {
    (1..=8)
        .map(|n| {
            Column::text(format!("Column number {n}"), move |row: &Nutrient| {
                format!("{} {n}", row.name)
            })
        })
        .collect()
}

fn sortable_columns() -> Vec<Column<Nutrient>> {
    vec![
        Column::text("Name", |n: &Nutrient| n.name.to_string()).sortable_by(|n| n.name),
        Column::text("Per serving", |n: &Nutrient| format!("{} g", n.grams))
            .numeric()
            .sortable(|a, b| a.grams.partial_cmp(&b.grams).unwrap_or(Ordering::Equal)),
    ]
}

fn table() -> AnyView {
    let first_two: Vec<Nutrient> = nutrients().into_iter().take(2).collect();
    view! {
        {state(
            "table",
            view! { <DataTable caption="Nutrition" columns=plain_columns() rows=first_two.clone() /> },
        )}
        {state(
            "table-sorted",
            view! {
                <DataTable
                    caption="Nutrition"
                    columns=sortable_columns()
                    rows=first_two
                    sort=(0, SortDir::Ascending)
                />
            },
        )}
        {state(
            "table-sortable",
            view! {
                <DataTable
                    caption="Sort me"
                    columns=sortable_columns()
                    rows=nutrients()
                />
            },
        )}
        {state(
            "table-empty",
            view! {
                <DataTable
                    caption="Nothing yet"
                    columns=plain_columns()
                    rows=no_rows()
                />
            },
        )}
        {state(
            "table-wide",
            view! {
                <DataTable
                    caption="Many columns, wider than the screen"
                    columns=wide_columns()
                    rows=nutrients()
                />
            },
        )}
        {state(
            "table-hidden-caption",
            view! {
                <DataTable
                    caption="Described by the heading above"
                    hide_caption=true
                    columns=plain_columns()
                    rows=nutrients()
                />
            },
        )}
    }
    .into_any()
}

// ---- files and day groups (0.6.0) --------------------------------------------------------------

/// What a picked file looks like in the demo's log: its name, its size and its first bytes in
/// hex (a bank file's cp1252 umlauts are not UTF-8: the bytes must arrive as they are).
fn file_line(file: &PickedFile) -> String {
    let head: Vec<String> = file
        .bytes
        .iter()
        .take(6)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("{} {} {}", file.name, file.bytes.len(), head.join(" "))
}

/// One batch of files as one log line.
fn batch_line(files: &[PickedFile]) -> String {
    files.iter().map(file_line).collect::<Vec<_>>().join(" | ")
}

fn files() -> AnyView {
    let single = RwSignal::new(Vec::<String>::new());
    let several = RwSignal::new(Vec::<String>::new());
    let texts_read = RwSignal::new(Vec::<String>::new());
    let working = RwSignal::new(false);
    let sent = RwSignal::new(Vec::<String>::new());
    let downloaded = RwSignal::new(String::new());
    let log = |target: RwSignal<Vec<String>>| {
        Callback::new(move |files: Vec<PickedFile>| {
            target.update(|lines| lines.push(batch_line(&files)));
        })
    };
    let lines = |source: RwSignal<Vec<String>>, name: &'static str| {
        view! {
            <ul data-log=name>
                {move || source.get().into_iter().map(|l| view! { <li>{l}</li> }).collect_view()}
            </ul>
        }
    };
    let day = |d: u32| aba_core::chart::Day::from_ymd(2026, 12, d).expect("a day");
    let groups = Signal::stored(vec![
        (day(16), vec!["Rent", "Coffee"]),
        (day(15), vec!["Train ticket"]),
        (day(14), vec![]),
        (
            day(13),
            vec!["A_payee_name_without_any_break_that_must_not_widen_the_page_at_all_on_a_phone"],
        ),
    ]);
    let day_row = Callback::new(|row: &'static str| row.into_any());
    view! {
        {state(
            "file-drop",
            view! {
                <FileDrop accept=".csv,text/csv,.txt" max_bytes=1024 * 1024 on_files=log(single) />
                {lines(single, "files")}
            },
        )}
        {state(
            "file-drop-multiple",
            view! {
                <FileDrop
                    accept=".csv,text/csv"
                    multiple=true
                    max_bytes=16
                    on_files=log(several)
                />
                {lines(several, "files")}
            },
        )}
        {state(
            "file-drop-busy",
            view! {
                <FileDrop
                    busy=working
                    on_files=Callback::new(move |files: Vec<PickedFile>| {
                        sent.update(|l| l.push(batch_line(&files)));
                        working.set(true);
                        set_timeout(move || working.set(false), Duration::from_millis(1200));
                    })
                />
                {lines(sent, "files")}
            },
        )}
        {state(
            "file-button",
            view! {
                <div class="btn-row">
                    <FileButton
                        label="Import pack"
                        accept=".json,application/json"
                        icon=Icon::ArrowUp
                        on_file=Callback::new(move |file: ImportedFile| {
                            texts_read.update(|l| l.push(format!("{} {}", file.name, file.text)));
                        })
                    />
                </div>
                {lines(texts_read, "files")}
            },
        )}
        {state(
            "download-bytes",
            view! {
                <div class="btn-row">
                    <button
                        class="btn"
                        type="button"
                        data-action="download-bytes"
                        on:click=move |_| {
                            let offered = try_download_bytes(
                                "probe.bin",
                                "application/octet-stream",
                                &[0xE4, 0x00, 0xFF, 0x41],
                            );
                            downloaded.set(if offered { "offered" } else { "refused" }.to_string());
                        }
                    >
                        "Download bytes"
                    </button>
                </div>
                <p data-download=move || downloaded.get()></p>
            },
        )}
        {state(
            "day-groups",
            view! { <DayGroupList groups row=day_row sticky_headings=true /> },
        )}
        {state("day-groups-plain", view! { <DayGroupList groups row=day_row /> })}
    }
    .into_any()
}

// ---- tooltip, facts, row tone (0.8.0) ---------------------------------------------------------

/// Six short facts, the first with an icon and a label.
fn six_facts() -> Vec<Fact> {
    vec![
        Fact::new("25 min").icon(Icon::Clock).label("Time"),
        Fact::new("4 servings").label("Servings"),
        Fact::new("Easy").label("Effort").tone(BadgeKind::Ok),
        Fact::new("Spicy").tone(BadgeKind::Warn),
        Fact::new("Raw egg").tone(BadgeKind::Danger),
        Fact::new("Keeps 3 days").tone(BadgeKind::Info),
    ]
}

fn tips() -> AnyView {
    let facts = Signal::derive(six_facts);
    let few = Signal::derive(|| vec![Fact::new("25 min").icon(Icon::Clock).label("Time")]);
    let long_tip = || "A tip that is long enough to need its full width, so a phone's edges decide where it stands: it stays inside the screen.";
    view! {
        {state(
            "tip-text",
            view! {
                <p>
                    "A word with a tip: "
                    <Tooltip tip=|| "Needs about 20 minutes" focusable=true>
                        <span id="tip-text-trigger">"Quick"</span>
                    </Tooltip>
                    " and the text goes on."
                </p>
            },
        )}
        {state(
            "tip-control",
            view! {
                <p>
                    <Tooltip tip=|| "Opens the details of this item">
                        <Button label="Details" />
                    </Tooltip>
                </p>
            },
        )}
        {state(
            "tip-below",
            view! {
                <p>
                    <Tooltip tip=|| "Stands below" place=TipPlace::Below focusable=true>
                        <span id="tip-below-trigger">"Below"</span>
                    </Tooltip>
                </p>
            },
        )}
        {state(
            "tip-facts",
            view! {
                <p>
                    <Tooltip
                        tip=move || view! { <FactList facts=facts /> }
                        focusable=true
                    >
                        <span id="tip-facts-trigger">"Facts"</span>
                    </Tooltip>
                </p>
            },
        )}
        {state(
            "tip-edges",
            view! {
                <div class="card">
                    <CardHead title="At the end">
                        <Tooltip tip=long_tip focusable=true>
                            <span id="tip-end-trigger">"End"</span>
                        </Tooltip>
                    </CardHead>
                </div>
                <p>
                    <Tooltip tip=long_tip focusable=true>
                        <span id="tip-start-trigger">"Start"</span>
                    </Tooltip>
                </p>
            },
        )}
        {state(
            "fact-list",
            view! { <FactList facts=facts /> },
        )}
        {state(
            "fact-list-one",
            view! { <FactList facts=few /> },
        )}
        {state(
            "row-tone",
            view! {
                <RowList label="Tones">
                    <Row title="Monday" meta="On plan" value="45 min" tone=BadgeKind::Ok>
                        <Badge kind=BadgeKind::Ok icon=Icon::Check>
                            "Done"
                        </Badge>
                    </Row>
                    <Row title="Tuesday" meta="A little short" value="30 min" tone=BadgeKind::Warn />
                    <Row title="Wednesday" meta="Missed" value="0 min" tone=BadgeKind::Danger />
                    <Row title="Thursday" meta="Rest day" value="20 min" tone=BadgeKind::Info />
                    <Row title="Friday" value="30 min" />
                </RowList>
            },
        )}
    }
    .into_any()
}

// ---- browse widgets (0.8.0) --------------------------------------------------------------------

fn browse() -> AnyView {
    let on = RwSignal::new(vec!["quick".to_string()]);
    let options = vec![
        ("quick".to_string(), "Quick".to_string()),
        ("veg".to_string(), "Vegetarian".to_string()),
        ("fav".to_string(), "Favourites".to_string()),
    ];
    let pick = Callback::new(|key: String| match key.as_str() {
        "quick" => Icon::Clock,
        "veg" => Icon::Leaf,
        _ => Icon::Heart,
    });
    let said = Callback::new(|key: String| {
        if key == "quick" {
            "Under 30 minutes".to_string()
        } else {
            String::new()
        }
    });
    let many: Vec<(String, String)> = (1..=12)
        .map(|n| (format!("c{n}"), format!("Option {n}")))
        .collect();
    let failed = RwSignal::new(false);
    view! {
        {state(
            "chips-icons",
            view! {
                <CheckChips label="Diet" name="diet" bind=on options=options.clone() option_icon=pick />
            },
        )}
        {state(
            "chips-icons-only",
            view! {
                <CheckChips
                    label="Filter"
                    name="filter"
                    bind=on
                    options=options.clone()
                    option_icon=pick
                    icons_only=true
                    option_title=said
                />
                <p class="muted" data-on=move || on.get().join(",")>
                    {move || on.get().join(", ")}
                </p>
            },
        )}
        {state(
            "chips-icons-only-many",
            view! {
                <CheckChips
                    label="Many"
                    bind=RwSignal::new(Vec::<String>::new())
                    options=many
                    option_icon=Callback::new(|_: String| Icon::Leaf)
                    icons_only=true
                />
            },
        )}
        {state(
            "image-fallback-icon",
            view! {
                <div class="gallery-frame">
                    <ImageWithFallback
                        src=BROKEN_PICTURE
                        alt="Leek"
                        failed=failed
                        fallback_icon=Icon::Leaf
                    />
                </div>
                <div class="gallery-frame">
                    <ImageWithFallback src=BROKEN_PICTURE alt="Lemon cake" />
                </div>
            },
        )}
    }
    .into_any()
}

/// A list that grows by `page` rows each time `ScrollMore` asks, until `limit` rows are there; a
/// load takes 150 ms. `data-calls` counts the asks, `data-rows` the rows, `data-busy` the load.
fn scroll_more_demo(page: usize, limit: usize, row_class: &'static str, load_ms: u64) -> AnyView {
    let rows = RwSignal::new(page);
    let calls = RwSignal::new(0_u32);
    let busy = RwSignal::new(false);
    let done = Signal::derive(move || rows.get() >= limit);
    let more = Callback::new(move |()| {
        calls.update(|n| *n += 1);
        busy.set(true);
        set_timeout(
            move || {
                rows.update(|n| *n += page);
                busy.set(false);
            },
            Duration::from_millis(load_ms),
        );
    });
    view! {
        {state(
            "scroll-more",
            view! {
                <div
                    id="scroll-demo"
                    data-calls=move || calls.get().to_string()
                    data-rows=move || rows.get().to_string()
                    data-busy=move || busy.get().to_string()
                    data-done=move || done.get().to_string()
                >
                    {move || {
                        (1..=rows.get())
                            .map(|n| view! { <div class=row_class>{format!("Row {n}")}</div> })
                            .collect_view()
                    }}
                    <ScrollMore on_more=more busy=busy done=done />
                </div>
            },
        )}
    }
    .into_any()
}

fn scroll_more() -> AnyView {
    // Twenty rows of 100 px (2000 px) per page, five pages.
    scroll_more_demo(20, 100, "demo-tall", 400)
}

fn scroll_more_short() -> AnyView {
    // Three rows of 40 px per page: the end stays in range for many pages.
    scroll_more_demo(3, 90, "demo-short", 100)
}

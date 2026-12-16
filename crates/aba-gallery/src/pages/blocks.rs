//! The gallery pages of
//! 0.5.0 states (rows, disclosure, data table, notice, avatar and image, Markdown): `pages(area)` returns the pages this file adds to
//! `area` (`/<area>/<slug>`, a slug unique in its area), every state in a [`state`](super::state)
//! section, as `widgets.rs` (frozen) does for 0.4. `mod.rs` appends them to the area's own pages.
//!
//! The states named like a fixture (`row-list-actions`, `table-stacked`, `markdown-task-lists`)
//! render exactly the fixture's example, so the browser tests compare the live markup with it.

use std::cmp::Ordering;

use aba_ui::*;
use leptos::prelude::*;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Widgets => vec![
            PageDef {
                slug: "rows-more",
                title: "Rows: actions, fold, current, quiet",
                about: "A row's own buttons, a fold under it, the current row and quiet rows (0.5.0).",
                frame: Frame::Gallery,
                view: rows_more,
            },
            PageDef {
                slug: "disclosure-more",
                title: "Disclosure: heading, id, held open",
                about: "The title as a heading, an anchor, an open state the app holds (0.5.0).",
                frame: Frame::Gallery,
                view: disclosure_more,
            },
            PageDef {
                slug: "table-more",
                title: "Data table: footer, row class, stacked",
                about: "Footer rows, a class per row, the stacked phone layout (0.5.0).",
                frame: Frame::Gallery,
                view: table_more,
            },
            PageDef {
                slug: "notice-more",
                title: "Notice: flash and info",
                about: "A flash that folds away in its place; the Info icon (0.5.0).",
                frame: Frame::Gallery,
                view: notice_more,
            },
            PageDef {
                slug: "avatar-more",
                title: "Avatar and image: colour, sizes, crop, fill",
                about: "An avatar's own colour, 96 px and fill, the whole picture, a crop; an image that fills its frame (0.5.0).",
                frame: Frame::Gallery,
                view: avatar_more,
            },
        ],
        Area::Flows => vec![PageDef {
            slug: "markdown-options",
            title: "Markdown: ids, links, tasks, text hook",
            about: "Heading ids, links to another site in a new tab, task lists, the app's text hook (0.5.0).",
            frame: Frame::Gallery,
            view: markdown_options,
        }],
        _ => Vec::new(),
    }
}

/// A picture that loads: an inline SVG as a `data:` URL (the CSP allows `data:` images), 4:3.
const PICTURE: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='320' height='240' viewBox='0 0 320 240'%3E%3Crect width='320' height='240' fill='%23c9d8c5'/%3E%3Ccircle cx='160' cy='120' r='64' fill='%23d98f2b'/%3E%3C/svg%3E";

/// A tall picture (a portrait, 2:3) with a face near its top: what a crop zooms onto.
const PORTRAIT: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='200' height='300' viewBox='0 0 200 300'%3E%3Crect width='200' height='300' fill='%23b7c7e0'/%3E%3Ccircle cx='100' cy='75' r='40' fill='%23e0a878'/%3E%3Crect x='40' y='130' width='120' height='170' rx='30' fill='%235a6f99'/%3E%3C/svg%3E";

/// A picture that cannot be decoded: the browser fires the image's `error` event.
const BROKEN_PICTURE: &str = "data:image/png;base64,AAAA";

// ---- rows ------------------------------------------------------------------------------------

/// The picture of a row's lead slot: a small square thumbnail.
fn row_thumb() -> impl IntoView {
    view! { <img src=PICTURE alt="" width="40" height="40" /> }
}

fn rows_more() -> AnyView {
    let done = RwSignal::new(false);
    let renamed = RwSignal::new(0_u32);
    let opened = RwSignal::new(0_u32);
    let day = RwSignal::new(1_usize);
    let days = ["Monday", "Tuesday", "Wednesday", "Thursday"];
    view! {
        {state(
            "row-list-actions",
            view! {
                <RowList>
                    <Row
                        title="Water the plants"
                        meta="Today"
                        actions=|| view! { <Button label="Done" /> }
                        below=|| {
                            view! {
                                <Disclosure title="Rename">
                                    <p>"A form."</p>
                                </Disclosure>
                            }
                        }
                    />
                    <Row title="Plank" value="2:00" actions=|| view! { <Button label="Edit" /> } />
                </RowList>
            },
        )}
        {state(
            "row-list-current",
            view! {
                <RowList>
                    <Row title="Monday" value="45 min" />
                    <Row title="Tuesday" meta="Today" value="30 min" current=true />
                </RowList>
            },
        )}
        {state(
            "row-list-quiet",
            view! {
                <RowList>
                    <Row title="Monday" meta="Done" value="45 min" quiet=true />
                    <Row title="Tuesday" value="30 min" />
                </RowList>
            },
        )}
        {state(
            "row-with-picture",
            view! {
                <RowList label="With a picture">
                    <Row title="Bench press" meta="3 sets" value="45" lead=row_thumb />
                    <Row title="Plank" lead=row_thumb />
                    <Row
                        title="A title with a very long word Averyveryveryverylongwordwithoutanyspace"
                        meta="and a second line that is long as well, to see how it wraps beside the picture"
                        value="1,234.5 kg"
                        lead=row_thumb
                    />
                </RowList>
            },
        )}
        {state(
            "row-as-link",
            view! {
                <RowList label="Rows that are links">
                    <Row
                        title="Bench press"
                        meta="The whole row is the link"
                        value="45"
                        lead=row_thumb
                        link="#row-as-link"
                    />
                    <Row title="Plank" link="#row-as-link" />
                    <Row
                        title="With a button at the end"
                        meta="The button keeps its own target"
                        link="#row-as-link"
                        actions=|| view! { <Button label="Edit" /> }
                    />
                    <Row title="Guide" meta="Opens in a new tab" link="https://example.org/" external=true />
                </RowList>
            },
        )}
        {state(
            "row-as-button",
            view! {
                <RowList label="Rows that are buttons">
                    <Row
                        title="Open the log"
                        meta=Signal::derive(move || format!("Opened {} times", opened.get()))
                        value="12"
                        lead=row_thumb
                        on_click=Callback::new(move |()| opened.update(|n| *n += 1))
                    />
                    <Row
                        title="A link that also counts"
                        link="#row-as-button"
                        on_click=Callback::new(move |()| opened.update(|n| *n += 1))
                    />
                </RowList>
            },
        )}
        {state(
            "row-actions-live",
            view! {
                <RowList label="Tasks">
                    <Row
                        title="Take out the paper bin"
                        meta=Signal::derive(move || {
                            if done.get() { "Done".to_string() } else { "Due today".to_string() }
                        })
                        quiet=done
                        actions=move || {
                            view! {
                                <Button
                                    label=Signal::derive(move || {
                                        if done.get() { "Open again".to_string() } else { "Done".to_string() }
                                    })
                                    id="row-done"
                                    on_click=Callback::new(move |()| done.update(|d| *d = !*d))
                                />
                            }
                        }
                        below=move || {
                            view! {
                                <Disclosure title="Rename" heading=3>
                                    <div class="field-group">
                                        <label class="field" for="row-rename">
                                            "Name"
                                        </label>
                                        <input id="row-rename" class="input" type="text" value="Take out the paper bin" />
                                    </div>
                                    <Button
                                        label="Save"
                                        kind=ButtonKind::Primary
                                        id="row-rename-save"
                                        on_click=Callback::new(move |()| renamed.update(|n| *n += 1))
                                    />
                                </Disclosure>
                            }
                        }
                    />
                    <Row
                        title="A task with a title long enough to wrap on a phone, Averyveryveryverylongwordwithoutanyspace"
                        meta="and a second line that is long as well"
                        value="3 min"
                        actions=|| {
                            view! {
                                <IconButton icon=Icon::Edit label="Edit the task" />
                                <IconButton icon=Icon::Trash label="Delete the task" />
                                <Button label="Later" kind=ButtonKind::Ghost />
                            }
                        }
                    />
                </RowList>
                <p id="row-renamed" class="muted">
                    {move || renamed.get()}
                </p>
            },
        )}
        {state(
            "row-plan",
            view! {
                <RowList label="This week">
                    {days
                        .iter()
                        .enumerate()
                        .map(|(at, name)| {
                            view! {
                                <Row
                                    title=*name
                                    value=format!("{} min", 30 + at * 5)
                                    meta=Signal::derive(move || {
                                        match at.cmp(&day.get()) {
                                            Ordering::Less => Some("Done".to_string()),
                                            Ordering::Equal => Some("Today".to_string()),
                                            Ordering::Greater => None,
                                        }
                                    })
                                    quiet=Signal::derive(move || at < day.get())
                                    current=Signal::derive(move || at == day.get())
                                />
                            }
                        })
                        .collect_view()}
                </RowList>
                <Button
                    label="Next day"
                    id="plan-next"
                    on_click=Callback::new(move |()| day.update(|d| *d = (*d + 1) % 4))
                />
            },
        )}
    }
    .into_any()
}

// ---- disclosure ------------------------------------------------------------------------------

fn disclosure_more() -> AnyView {
    let open = RwSignal::new(true);
    let held = RwSignal::new(false);
    let toggles = RwSignal::new(0_u32);
    view! {
        {state(
            "disclosure-heading",
            view! {
                <Disclosure title="Nutrition" heading=3 id="nutrition" bind=open>
                    <p>"Per serving."</p>
                </Disclosure>
            },
        )}
        {state(
            "disclosure-held",
            view! {
                <div class="btn-row">
                    <Button label="Open it" id="held-open" on_click=Callback::new(move |()| held.set(true)) />
                    <Button label="Close it" id="held-close" on_click=Callback::new(move |()| held.set(false)) />
                </div>
                <Disclosure
                    title="Edit the name"
                    heading=2
                    id="held"
                    bind=held
                    on_toggle=Callback::new(move |_| toggles.update(|n| *n += 1))
                >
                    <p>"The app opens and closes it (after a save, say); the person can too."</p>
                </Disclosure>
                <p class="muted">
                    "Open: "
                    <span id="held-state">{move || held.get().to_string()}</span>
                    ", toggled by the person: "
                    <span id="held-toggles">{move || toggles.get()}</span>
                </p>
            },
        )}
        {state(
            "disclosure-anchor",
            view! {
                <p>
                    <a href="#rename-anchor">"To the renaming"</a>
                </p>
                <Disclosure title="Renaming" heading=4 count=2_u32 id="rename-anchor">
                    <p>"A link with #rename-anchor leads here."</p>
                </Disclosure>
                <Disclosure
                    title="A heading so long that it has to wrap beside its chevron on a small phone screen"
                    heading=3
                    open=true
                >
                    <p>"Averyveryveryverylongwordwithoutanyspace and more words."</p>
                </Disclosure>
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
    ]
}

fn plain_columns() -> Vec<Column<Nutrient>> {
    vec![
        Column::text("Name", |n: &Nutrient| n.name.to_string()),
        Column::text("Per serving", |n: &Nutrient| format!("{} g", n.grams)).numeric(),
    ]
}

/// A row of a wider table: an ingredient of a powder, per day and per batch.
#[derive(Clone)]
struct Part {
    name: &'static str,
    per_day: f64,
    per_batch: f64,
    cost: f64,
    note: &'static str,
    extra: bool,
}

fn parts() -> Vec<Part> {
    vec![
        Part {
            name: "Oat flakes",
            per_day: 80.0,
            per_batch: 560.0,
            cost: 0.21,
            note: "Fine ones mix better",
            extra: false,
        },
        Part {
            name: "Whey powder with a long name, Averyveryverylongwordwithoutspace",
            per_day: 30.0,
            per_batch: 210.0,
            cost: 0.64,
            note: "Unflavoured",
            extra: false,
        },
        Part {
            name: "Cocoa",
            per_day: 5.0,
            per_batch: 35.0,
            cost: 0.05,
            note: "Not in the powder: added when mixing",
            extra: true,
        },
    ]
}

fn part_columns() -> Vec<Column<Part>> {
    vec![
        Column::text("Ingredient", |p: &Part| p.name.to_string()).sortable_by(|p| p.name),
        Column::text("Per day", |p: &Part| format!("{} g", p.per_day))
            .numeric()
            .sortable(|a, b| a.per_day.partial_cmp(&b.per_day).unwrap_or(Ordering::Equal)),
        Column::text("Per batch", |p: &Part| format!("{} g", p.per_batch)).numeric(),
        Column::text("Per day in €", |p: &Part| format!("{:.2} €", p.cost)).numeric(),
        Column::text("Note", |p: &Part| p.note.to_string()),
    ]
}

/// Columns with the note in the middle, so an empty note is an empty cell between two full ones.
fn gap_columns() -> Vec<Column<Part>> {
    vec![
        Column::text("Ingredient", |p: &Part| p.name.to_string()),
        Column::text("Note", |p: &Part| p.note.to_string()),
        Column::text("Per day", |p: &Part| format!("{} g", p.per_day)).numeric(),
    ]
}

fn table_more() -> AnyView {
    let salt = Part {
        name: "Salt",
        per_day: 1.0,
        per_batch: 7.0,
        cost: 0.01,
        note: "",
        extra: false,
    };
    let total = Part {
        name: "Total",
        per_day: 115.0,
        per_batch: 805.0,
        cost: 0.90,
        note: "",
        extra: false,
    };
    let extra_class = Callback::new(|p: Part| {
        if p.extra {
            "muted".to_string()
        } else {
            String::new()
        }
    });
    view! {
        {state(
            "table-footer",
            view! {
                <DataTable
                    caption="Nutrition"
                    columns=plain_columns()
                    rows=nutrients()
                    footer=vec![Nutrient { name: "Total", grams: 20.0 }]
                />
            },
        )}
        {state(
            "table-row-class",
            view! {
                <DataTable
                    caption="Nutrition"
                    columns=plain_columns()
                    rows=nutrients()
                    row_class=Callback::new(|n: Nutrient| {
                        if n.name == "Fat" { "muted".to_string() } else { String::new() }
                    })
                />
            },
        )}
        {state(
            "table-stacked",
            view! {
                <DataTable caption="Nutrition" columns=plain_columns() rows=nutrients() stacked=true />
            },
        )}
        {state(
            "table-stacked-wide",
            view! {
                <DataTable
                    caption="The powder"
                    columns=part_columns()
                    rows=parts()
                    footer=vec![total]
                    row_class=extra_class
                    sort=(1, SortDir::Descending)
                    stacked=true
                />
            },
        )}
        {state(
            "table-stacked-gap",
            view! {
                <DataTable
                    caption="A row with an empty note"
                    columns=gap_columns()
                    rows=vec![salt, parts()[2].clone()]
                    stacked=true
                />
            },
        )}
        {state(
            "table-wide-not-stacked",
            view! {
                <DataTable
                    caption="The powder, scrolling"
                    columns=part_columns()
                    rows=parts()
                    row_class=extra_class
                />
            },
        )}
        {state(
            "table-stacked-empty",
            view! {
                <DataTable
                    caption="Nothing yet"
                    columns=plain_columns()
                    rows=no_rows()
                    stacked=true
                />
            },
        )}
    }
    .into_any()
}

// ---- notice ----------------------------------------------------------------------------------

fn notice_more() -> AnyView {
    let saves = RwSignal::new(0_u32);
    let rounds = RwSignal::new(1_u32);
    view! {
        {state(
            "notice-flash-kept",
            view! {
                <Button
                    label="Save again"
                    id="flash-again"
                    on_click=Callback::new(move |()| rounds.update(|n| *n += 1))
                />
                <Notice
                    kind=NoticeKind::Ok
                    text=Signal::derive(move || format!("Saved ({}).", rounds.get()))
                    announce=true
                    flash=true
                />
            },
        )}
        {state(
            "notice-flash",
            view! { <Notice kind=NoticeKind::Ok text="Saved." announce=true flash=true /> },
        )}
        {state("notice-info", view! { <Notice kind=NoticeKind::Info text="Notes sit in the page." /> })}
        {state(
            "notice-flash-live",
            view! {
                <Button
                    label="Save"
                    id="flash-save"
                    on_click=Callback::new(move |()| saves.update(|n| *n += 1))
                />
                <div id="flash-slot">
                    {move || {
                        let n = saves.get();
                        (n > 0)
                            .then(|| {
                                view! {
                                    <Notice
                                        kind=NoticeKind::Ok
                                        title="Saved"
                                        text=format!("The plan was saved ({n}).")
                                        announce=true
                                        flash=true
                                    />
                                }
                            })
                    }}
                </div>
                <p id="after-flash">"This line moves up when the flash has folded away."</p>
            },
        )}
        {state(
            "notice-flash-kinds",
            view! {
                <Notice kind=NoticeKind::Info text="Moved to the end." flash=true />
                <Notice kind=NoticeKind::Warn text="Saved on this device only." flash=true />
                <Notice
                    kind=NoticeKind::Ok
                    title="A title that is rather long for such a small place"
                    text="Averyveryveryverylongwordwithoutanyspacetoseehowtheflashbreaksit"
                    flash=true
                />
            },
        )}
    }
    .into_any()
}

// ---- avatar and image ------------------------------------------------------------------------

/// A crop chosen by the picture's shape, as an app does it once the picture has loaded: a
/// portrait is zoomed onto its upper part, a square a little, a landscape not at all.
fn crop_by_shape(width: u32, height: u32) -> AvatarCrop {
    if width == 0 || height == 0 {
        return AvatarCrop::CENTRE;
    }
    let ratio = f64::from(height) / f64::from(width);
    if ratio >= 1.25 {
        AvatarCrop::new(50.0, 25.0, 1.7)
    } else if ratio >= 0.8 {
        AvatarCrop::new(50.0, 30.0, 1.25)
    } else {
        AvatarCrop::CENTRE
    }
}

fn avatar_more() -> AnyView {
    let crop = RwSignal::new(AvatarCrop::CENTRE);
    let loaded = RwSignal::new(String::new());
    let failed = RwSignal::new(true);
    view! {
        {state(
            "avatar-colour",
            view! {
                <div class="btn-row">
                    <Avatar name="Lou Beispiel" colour="#7a3e9d" />
                    <Avatar name="Mia Muster" colour="#f5d76e" size=AvatarSize::Large />
                    <Avatar name="Ole" colour="#1a5fb4" size=AvatarSize::XLarge />
                    <Avatar name="Pia Probe" colour="#7a3e9d" src=PICTURE size=AvatarSize::Large />
                    <Avatar name="Broken Picture" colour="#2a7a4a" src=BROKEN_PICTURE size=AvatarSize::Large />
                </div>
            },
        )}
        {state(
            "avatar-sizes-more",
            view! {
                <div class="btn-row">
                    <Avatar name="Kai Muster" size=AvatarSize::Small />
                    <Avatar name="Kai Muster" />
                    <Avatar name="Kai Muster" size=AvatarSize::Large />
                    <Avatar name="Kai Muster" size=AvatarSize::XLarge />
                    <Avatar name="Kai Muster" src=PICTURE size=AvatarSize::XLarge />
                </div>
            },
        )}
        {state(
            "avatar-fill",
            view! {
                <ul class="tiles">
                    <li>
                        <div class="tile">
                            <Avatar name="Kai Muster" src=PICTURE size=AvatarSize::Fill />
                            <span class="tile-name">"Kai Muster"</span>
                        </div>
                    </li>
                    <li>
                        <div class="tile">
                            <Avatar name="Lou Beispiel" colour="#7a3e9d" size=AvatarSize::Fill />
                            <span class="tile-name">"Lou Beispiel"</span>
                        </div>
                    </li>
                </ul>
            },
        )}
        {state(
            "avatar-whole",
            view! { <Avatar name="Kai Muster" src=PORTRAIT size=AvatarSize::XLarge whole=true /> },
        )}
        {state(
            "avatar-crop",
            view! {
                <div class="btn-row">
                    <Avatar
                        name="Kai Muster"
                        src=PORTRAIT
                        size=AvatarSize::Large
                        crop=crop
                        on_load=Callback::new(move |(w, h): (u32, u32)| {
                            loaded.set(format!("{w}x{h}"));
                            crop.set(crop_by_shape(w, h));
                        })
                    />
                    <Avatar name="Kai Muster" src=PORTRAIT size=AvatarSize::Large />
                </div>
                <p id="crop-loaded" class="muted">
                    {move || loaded.get()}
                </p>
            },
        )}
        {state(
            "image-fill",
            view! {
                <div
                    class="gallery-frame"
                    style:width="160px"
                    style:height="120px"
                    style:overflow="hidden"
                    style:border-radius="12px"
                    style:border="1px solid var(--border)"
                >
                    <ImageWithFallback src=PICTURE alt="Tomato soup" fill=true />
                </div>
            },
        )}
        {state(
            "image-fallback-fill",
            view! {
                <div
                    class="gallery-frame"
                    style:width="160px"
                    style:height="64px"
                    style:overflow="hidden"
                    style:border-radius="12px"
                    style:border="1px solid var(--border)"
                >
                    <ImageWithFallback src=PICTURE alt="Tomato soup" fill=true failed=failed />
                </div>
            },
        )}
    }
    .into_any()
}

// ---- Markdown --------------------------------------------------------------------------------

const MD_EVERYTHING: &str = "\
# A log of the week

Go to [the method](#method) or [the shop](https://example.org/shop), or write to \
[the kitchen](mailto:kitchen@example.org).

## Method

- [x] Soak the oats
- [ ] Mix the powder
  - [ ] Weigh it first
- plain point

## Method

Again, so the id is numbered. Set m_m and P_1 in text, not in `code m_m`.

```
m_m stays code
```

| Day | Done |
|:----|-----:|
| Mon | 3 |

Averyveryveryverylongwordwithoutanyspacetoseehowtheblockbreaksit and [a long link to another \
site that wraps](https://example.org/a/very/long/path/that/keeps/going).
";

/// The gallery's text hook: `x_y` as an x with a lowered y (as an app sets its symbols).
fn subscripts(text: String) -> Option<String> {
    if !text.contains('_') {
        return None;
    }
    let mut out = String::new();
    let mut lowered = false;
    for c in text.chars() {
        match c {
            '_' => {
                out.push_str("<sub>");
                lowered = true;
            }
            c if lowered && !c.is_alphanumeric() => {
                out.push_str("</sub>");
                lowered = false;
                push_escaped(&mut out, c);
            }
            c => push_escaped(&mut out, c),
        }
    }
    if lowered {
        out.push_str("</sub>");
    }
    Some(out)
}

fn push_escaped(out: &mut String, c: char) {
    match c {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '"' => out.push_str("&quot;"),
        c => out.push(c),
    }
}

fn markdown_options() -> AnyView {
    view! {
        {state(
            "markdown-heading-ids",
            view! {
                <Markdown
                    text="## Steps\n\nMix.\n\n## Steps\n\n### Next time (B2)"
                    heading_ids=true
                />
            },
        )}
        {state(
            "markdown-external-links",
            view! {
                <Markdown
                    text="[Shop](https://example.org/shop) and [the recipe](/recipes/3)."
                    external_links=true
                />
            },
        )}
        {state(
            "markdown-task-lists",
            view! { <Markdown text="- [x] Flour\n- [ ] Sugar" task_lists=true /> },
        )}
        {state(
            "markdown-text-hook",
            view! {
                <Markdown
                    text="Set m_m, not `m_m`."
                    text_hook=Callback::new(|text: String| {
                        text.contains("m_m").then(|| text.replace("m_m", "m<sub>m</sub>"))
                    })
                />
            },
        )}
        {state(
            "markdown-heading-links",
            view! {
                <Markdown
                    text="See [the prep](#prep) and [the tips](#tips), not [away](/log/b2#prep).\n\n## Prep\n\n## Tips"
                    heading_ids=true
                />
            },
        )}
        {state(
            "markdown-footnotes",
            view! {
                <Markdown
                    text="Mix well.[^a] Then rest.[^b]\n\n[^a]: Stir slowly.\n[^b]: Cover it."
                    footnotes=true
                />
            },
        )}
        {state(
            "markdown-html-comments",
            view! {
                <Markdown
                    text="Before<!-- note --> after.\n\n<!-- a block -->\n\n<!--\nmany\nlines\n-->\n\n<b>raw</b>"
                    drop_html_comments=true
                />
            },
        )}
        {state(
            "markdown-address-hook",
            view! {
                <Markdown
                    text="[Notes](notes/b.md) ![Cover](cover.png) [Elsewhere](https://example.org)"
                    address_hook=Callback::new(|(url, image): (String, bool)| {
                        if url.contains(':') {
                            return None;
                        }
                        let page = if image { "/picture" } else { "/view" };
                        Some(format!("{page}?path={url}"))
                    })
                />
            },
        )}
        {state(
            "markdown-everything",
            view! {
                <Markdown
                    text=MD_EVERYTHING
                    heading_ids=true
                    external_links=true
                    task_lists=true
                    text_hook=Callback::new(subscripts)
                />
            },
        )}
    }
    .into_any()
}

fn no_rows() -> Vec<Nutrient> {
    Vec::new()
}

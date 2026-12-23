//! The gallery page of an app frame whose page is exactly one screen high and keeps the bar
//! (`AppFrame one_screen`, 0.13.0): `/flows/app-frame-one-screen`. A strip, five entries with icons, a
//! grid of values that is as high as the room. The query says what else there is, joined by dots:
//! `?with=long.note.fab`: `off` (without the prop), `long` (content of two screens), `note` (the offline
//! line), `fab`, `editor` (unsaved changes), `more` (seven entries, three of them behind More), `full`
//! (a full-screen view, which hides the bar). The
//! entry "Log" is a page that scrolls. Invented values.

use aba_ui::*;
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use super::{Area, Frame, PageDef};

/// The page this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Flows => vec![PageDef {
            slug: "app-frame-one-screen",
            title: "App frame: a page one screen high with the bar",
            about: "0.13.0: a live dashboard that never scrolls on a phone; strip, page and bar share the screen.",
            frame: Frame::Bare,
            view,
        }],
        _ => Vec::new(),
    }
}

/// The address of the page's view `at`.
fn address(at: &str) -> String {
    format!("/flows/app-frame-one-screen?at={at}")
}

fn view() -> AnyView {
    let query = use_query_map();
    let with = query.read_untracked().get("with").unwrap_or_default();
    let has = move |what: &str| with.split('.').any(|one| one == what);
    let at = Memo::new(move |_| query.read().get("at").unwrap_or_else(|| "live".to_string()));
    let path = Signal::derive(move || address(&at.get()));
    let (on, long, note) = (!has("off"), has("long"), has("note"));
    let (fab, editor, more) = (has("fab"), has("editor"), has("more"));
    let full = has("full");
    let one_screen = Signal::derive(move || on && at.get() != "log");
    let mut nav = vec![
        NavLink::new(address("live"), "Live").with_icon(Icon::Gauge),
        NavLink::new(address("map"), "Map").with_icon(Icon::MapPin),
        NavLink::new(address("log"), "Log").with_icon(Icon::Book),
        NavLink::new(address("checks"), "Checks").with_icon(Icon::Check),
    ];
    if more {
        for (at, label) in [("sound", "Sound"), ("look", "Look"), ("about", "About")] {
            nav.push(
                NavLink::new(address(at), label)
                    .with_icon(Icon::Star)
                    .in_more(),
            );
        }
    } else {
        nav.push(NavLink::new(address("settings"), "Settings").with_icon(Icon::Gear));
    }
    let strip = || {
        view! {
            <StatusStrip label="Plant status">
                <Readout label="Level" value=12.4 widest=-120.0 digits=1 unit="m" size=ReadoutSize::Compact />
                <Readout label="Battery" value=11.9 widest=-12.0 digits=1 unit="V" size=ReadoutSize::Compact />
                <Readout label="Signal" value=-71.0 widest=-120.0 digits=0 unit="dBm" size=ReadoutSize::Compact />
                <Readout label="Wind" value=4.2 widest=-24.0 digits=1 unit="m/s" size=ReadoutSize::Compact />
            </StatusStrip>
        }
    };
    let page = move || {
        if at.get() == "log" {
            view! {
                <Page>
                    <PageHead title="Log" />
                    {(0..60).map(|n| view! { <p>{format!("Line {n}")}</p> }).collect_view()}
                </Page>
            }
            .into_any()
        } else {
            view! {
                <Page>
                    <PageHead title="Live" hide_title=true />
                    <div class="v0130-grid" class:fills=!long && !editor>
                        {["Depth", "Speed", "Heading", "Pressure", "Current", "Distance"]
                            .map(|label| {
                                view! {
                                    <Readout label=label value=12.0 widest=-120.0 digits=0 unit="m" />
                                }
                            })
                            .collect_view()}
                    </div>
                    {long
                        .then(|| {
                            view! {
                                {(0..40).map(|n| view! { <p>{format!("Line {n}")}</p> }).collect_view()}
                                <p>
                                    <a id="last-link" href=address("map")>
                                        "The end"
                                    </a>
                                </p>
                                // Placed absolutely, far down: a hidden legend is such a thing.
                                <CheckChips
                                    label="Which values"
                                    options=vec![("depth".to_string(), "Depth".to_string())]
                                    bind=RwSignal::new(Vec::<String>::new())
                                />
                                <span class="sr-only">"The end of the values"</span>
                            }
                        })}
                    {editor
                        .then(|| {
                            let note = RwSignal::new(String::new());
                            view! {
                                <EditorFrame
                                    dirty=true
                                    on_save=Callback::new(|()| ())
                                    on_discard=Callback::new(|()| ())
                                >
                                    <TextField label="Note" bind=note />
                                    <p>"More of the form"</p>
                                </EditorFrame>
                            }
                        })}
                </Page>
            }
            .into_any()
        }
    };
    view! {
        <AppFrame app="Plant" lang=use_lang() nav path strip one_screen offline_note=note full_screen=full>
            {page}
            {fab.then(|| view! { <FloatingButton icon=Icon::Plus label="New note" /> })}
        </AppFrame>
    }
    .into_any()
}

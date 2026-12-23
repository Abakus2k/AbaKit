//! The gallery pages of the head of a screen and of what the app frame does around a page (0.13.0):
//! `/widgets/page-head` (every form, and one whose texts and action come later) and
//! `/flows/app-frame-head` (a frame with the offline line, a way back that is followed, a full-screen
//! view and a start that waits). Invented recipes.

use aba_ui::*;
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use super::{Area, Frame, PageDef, state};

/// The pages this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Widgets => vec![PageDef {
            slug: "page-head",
            title: "The head of a screen",
            about: "PageHead: the way back, the title, a line below and the actions; room is kept for what comes later.",
            frame: Frame::Gallery,
            view: heads,
        }],
        Area::Flows => vec![PageDef {
            slug: "app-frame-head",
            title: "App frame: a screen's head, the offline line, the start",
            about: "0.13.0: a way back that is followed, the line that says offline, a full-screen view, and ready.",
            frame: Frame::Bare,
            view: frame,
        }],
        _ => Vec::new(),
    }
}

const LONG: &str = "Pancakes with apples, cinnamon and a little lemon for a slow Sunday morning";

fn icons() -> impl IntoView {
    view! {
        <IconButton icon=Icon::Edit label="Edit" />
        <IconButton icon=Icon::Send label="Send" />
        <IconButton icon=Icon::Trash label="Delete" />
    }
}

fn heads() -> AnyView {
    view! {
        {state("title", view! { <PageHead title="Pancakes" /> })}
        {state(
            "full",
            view! {
                <PageHead
                    title="Pancakes"
                    back=("Recipes", "/widgets")
                    sub="Four people, 20 minutes"
                    actions=|| view! { <Button label="Add to week" /> }
                />
            },
        )}
        {state(
            "long",
            view! {
                <PageHead
                    title=LONG
                    back=("Every recipe of the house, also the ones nobody has cooked yet", "/widgets")
                    sub="Four people, 20 minutes"
                    actions=|| view! { <Button label="Add to week" /> }
                />
            },
        )}
        {state(
            "beside",
            view! { <PageHead title="Pancakes" actions=icons actions_beside=true /> },
        )}
        {state(
            "beside-long",
            view! { <PageHead title=LONG back=("Recipes", "/widgets") actions=icons actions_beside=true /> },
        )}
        {state(
            "hidden",
            view! {
                <PageHead title="Live" hide_title=true />
                <p>"The dashboard"</p>
            },
        )}
        {state("later", later())}
    }
    .into_any()
}

/// A head whose title, line and action come one after the other.
fn later() -> impl IntoView {
    let title = RwSignal::new(String::new());
    let line = RwSignal::new(String::new());
    let action = RwSignal::new(false);
    view! {
        <div class="btn-row">
            <Button id="head-title" label="Title" on_click=Callback::new(move |()| title.set("Pancakes".into())) />
            <Button id="head-sub" label="Line" on_click=Callback::new(move |()| line.set("Four people".into())) />
            <Button id="head-action" label="Action" on_click=Callback::new(move |()| action.update(|a| *a = !*a)) />
        </div>
        <PageHead
            title=title
            back=("Recipes", "/widgets")
            sub=line
            actions=move || action.get().then(|| view! { <Button label="Add to week" /> })
        />
        <p id="after-head">"After the head"</p>
    }
}

/// A frame whose path is the query's `at`, so its links are followed without a new page: `list`, or
/// `recipe` with a way back to it. The buttons are the app's own state.
fn frame() -> AnyView {
    let query = use_query_map();
    let at = Memo::new(move |_| query.read().get("at").unwrap_or_else(|| "list".to_string()));
    let path = Signal::derive(move || format!("/flows/app-frame-head?at={}", at.get()));
    let server_gone = RwSignal::new(false);
    let full = RwSignal::new(false);
    let ready = RwSignal::new(query.read_untracked().get("wait").is_none());
    let loads = RwSignal::new(0_u32);
    let built = RwSignal::new(0_u32);
    // A test drives these from outside the pages, also while the start still waits.
    let on = |name: &'static str, act: fn(&mut bool), signal: RwSignal<bool>| {
        let handle = window_event_listener_untyped(name, move |_| signal.update(act));
        on_cleanup(move || handle.remove());
    };
    on("demo-ready", |ready| *ready = true, ready);
    on("demo-unready", |ready| *ready = false, ready);
    on("demo-server", |gone| *gone = !*gone, server_gone);
    on("demo-full", |full| *full = !*full, full);
    let nav = vec![
        NavLink::new("/flows/app-frame-head?at=list", "Recipes").with_icon(Icon::Book),
        NavLink::new("/flows/app-frame-head?at=week", "Week").with_icon(Icon::Calendar),
    ];
    view! {
        <AppFrame
            app="Kitchen"
            lang=use_lang()
            nav=nav
            path=path
            full_screen=full
            offline_note=true
            offline=server_gone
            on_reconnect=Callback::new(move |()| loads.update(|n| *n += 1))
            ready=ready
        >
            {
                built.update(|n| *n += 1);
                view! {
                    <Page>
                        {move || {
                            if at.get() == "recipe" {
                                view! {
                                    <PageHead
                                        title="Pancakes"
                                        back=("Recipes", "/flows/app-frame-head?at=list")
                                        sub="Four people, 20 minutes"
                                        actions=|| view! { <Button label="Add to week" /> }
                                    />
                                }
                                    .into_any()
                            } else {
                                view! { <PageHead title="Recipes" /> }.into_any()
                            }
                        }}
                        <p>
                            <a id="to-recipe" href="/flows/app-frame-head?at=recipe">
                                "Pancakes"
                            </a>
                        </p>
                        <p id="loads">{move || loads.get().to_string()}</p>
                        <p id="built">{move || built.get().to_string()}</p>
                    </Page>
                }
            }
        </AppFrame>
    }
    .into_any()
}

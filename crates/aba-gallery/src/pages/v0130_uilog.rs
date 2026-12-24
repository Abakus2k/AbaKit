//! The usage log's demo app (0.13.0): `/?demo=uilog` (also `/recipes?demo=uilog` and the other
//! addresses) is a whole app in place of the gallery (`main.rs`), with what the capture has to tell
//! apart: a page of three screens, a sheet with a long form, a menu, a fold, a busy and a dead button,
//! a quiet pad, values that change ten times a second, and widgets that tell a wait or a note.
//!
//! The query says how the app starts its log: `&log=strict`, `&log=nokeys` or `&log=off` for the level,
//! `&asks=1` for an app that may ask its server, `&routes=0` for one without route patterns.
//!
//! `/flows/usage-log-quiet` shows [`Quiet`]: its content lies as if it were not there.

use std::time::Duration;

use aba_core::uilog::UiRoutes;
use aba_ui::*;
use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::use_location;
use leptos_router::path;

use super::{Area, Frame, PageDef, state};

/// The page this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Flows => vec![PageDef {
            slug: "usage-log-quiet",
            title: "Usage log: a quiet part",
            about: "0.13.0: nothing inside Quiet is recorded, and it takes no part in the layout (the demo app of the usage log is at /?demo=uilog).",
            frame: Frame::Gallery,
            view: quiet,
        }],
        _ => Vec::new(),
    }
}

/// The query's value of `name`.
fn query(name: &str) -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    web_sys::UrlSearchParams::new_with_str(&search)
        .ok()?
        .get(name)
}

/// Whether the address asks for the demo app in place of the gallery.
pub fn wanted() -> bool {
    query("demo").as_deref() == Some("uilog")
}

const ROUTES: UiRoutes = UiRoutes::new(&[
    "/",
    "/recipes",
    "/recipes/:id",
    "/live",
    "/many",
    "/settings",
]);

/// The demo app: what `main.rs` mounts instead of the gallery.
#[component]
pub fn Demo() -> impl IntoView {
    view! {
        <Router>
            <DemoFrame />
        </Router>
    }
}

#[component]
fn DemoFrame() -> impl IntoView {
    let path: Signal<String> = use_location().pathname.into();
    let nav = five_places(vec![
        NavLink::new("/", "Week").with_icon(Icon::Calendar),
        NavLink::new("/recipes", "Recipes").with_icon(Icon::Book),
        NavLink::new("/live", "Live").with_icon(Icon::Clock),
        NavLink::settings(),
    ]);
    let level = match query("log").as_deref() {
        Some("strict") => UiLog::Strict,
        Some("nokeys") => UiLog::NoKeys,
        Some("off") => UiLog::Off,
        _ => UiLog::Full,
    };
    let asks = query("asks").is_some();
    let pages = move || {
        view! {
            <Routes fallback=|| view! { <Page><PageHead title="?" /></Page> }>
                <Route path=path!("/") view=Week />
                <Route path=path!("/recipes") view=Recipes />
                <Route path=path!("/recipes/:id") view=Recipe />
                <Route path=path!("/live") view=Live />
                <Route path=path!("/many") view=Many />
                <Route path=path!("/settings") view=Settings />
            </Routes>
        }
    };
    if query("routes").as_deref() == Some("0") {
        view! {
            <AppFrame app="Pantry" lang=Lang::English nav=nav path=path ui_log=level ui_log_asks=asks>
                {pages()}
            </AppFrame>
        }
        .into_any()
    } else {
        view! {
            <AppFrame
                app="Pantry"
                lang=Lang::English
                nav=nav
                path=path
                ui_routes=ROUTES
                ui_log=level
                ui_log_asks=asks
            >
                {pages()}
            </AppFrame>
        }
        .into_any()
    }
}

/// Marks the page as usable for the browser tests, as the gallery's root does.
fn mark_ready() {
    Effect::new(move |_| {
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-demo-ready", "1");
        }
    });
}

/// `lines` paragraphs, to make a page long.
fn filler(lines: usize) -> impl IntoView {
    (1..=lines)
        .map(|n| view! { <p>"Shelf " {n} ": flour, rice and beans."</p> })
        .collect_view()
}

#[component]
fn Week() -> impl IntoView {
    mark_ready();
    let toasts = expect_context::<Toasts>();
    let form = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let shown = RwSignal::new(0_u32);
    let broken = RwSignal::new(false);
    let secret = RwSignal::new(String::new());
    let digits = RwSignal::new(0_u32);
    let choice = RwSignal::new("rice".to_string());
    let copy = Callback::new(move |()| shown.update(|n| *n += 1));
    let items = vec![
        MenuItem::new("Copy", copy).icon(Icon::Copy),
        MenuItem::new("Share", copy),
    ];
    view! {
           <Page>
               <PageHead title="This week" />
               <div class="btn-row">
                   <Button
                       id="open-form"
                       label="Add"
                       icon=Icon::Plus
                       ui=ui_name!("add-dish")
                       on_click=Callback::new(move |()| form.set(true))
                   />
                   <Button id="count" label="Count" on_click=Callback::new(move |()| shown.update(|n| *n += 1)) />
                   <Button id="dead" label="Nothing" on_click=Callback::new(|()| ()) />
                   <Button id="off" label="Not now" disabled=true />
                   <Button
                       id="busy"
                       label="Send"
                       busy=busy
                       on_click=Callback::new(move |()| {
                           busy.set(true);
                           set_timeout(
                               move || {
                                   busy.try_set(false);
                               },
                               Duration::from_millis(3000),
                           );
                       })
                   />
                   <ActionMenu trigger_label="More actions" items=items />
               </div>
               <p id="shown">{shown}</p>
               <p id="words">"Monday: rice with beans."</p>
               <Disclosure title="Notes" id="notes">
                   <p>"Buy flour."</p>
               </Disclosure>
               <Quiet>
                   <div class="btn-row">
                       <Button id="pad-1" label="1" on_click=Callback::new(move |()| digits.update(|n| *n += 1)) />
                       <Button id="pad-2" label="2" on_click=Callback::new(move |()| digits.update(|n| *n += 1)) />
                   </div>
                   <TextField label="Code" id="code" bind=RwSignal::new(String::new()) />
                   <p id="digits">{digits}</p>
               </Quiet>
               <TextField label="Password" id="secret" kind=TextKind::Password bind=secret />
               <TextField label="Shelf" id="shelf" bind=RwSignal::new(String::new()) />
               <Checkbox label="Every week" id="weekly" switch=true bind=RwSignal::new(false) />
               <RadioGroup
                   label="With"
                   bind=choice
                   options=vec![
                       RadioOption::new("rice".to_string(), "Rice"),
                       RadioOption::new("beans".to_string(), "Beans"),
                       RadioOption::new("bread".to_string(), "Bread"),
                   ]
               />
               <div class="btn-row">
                   <Button
                       id="tell"
                       label="Tell"
                       on_click=Callback::new(move |()| {
    toasts.info("Saved."); })
                   />
                   <Button id="fail" label="Fail" on_click=Callback::new(move |()| broken.set(true)) />
               </div>
               <Show when=move || broken.get()>
                   <ErrorBox message="No shelf there." />
               </Show>
               {filler(50)}
               <Button id="last" label="Last" on_click=Callback::new(move |()| shown.update(|n| *n += 1)) />
           </Page>
           <Sheet
               open=form
               title="A dish"
               back_closes=true
               ui=ui_name!("dish-form")
               footer=move || {
                   view! {
                       <Button
                           id="save"
                           label="Save"
                           icon=Icon::Check
                           ui=ui_name!("save-dish")
                           on_click=Callback::new(move |()| form.set(false))
                       />
                   }
               }
           >
               <Form />
           </Sheet>
       }
}

/// A form longer than any screen.
#[component]
fn Form() -> impl IntoView {
    let amount = RwSignal::new(2.0);
    let heat = RwSignal::new(0.0);
    let shelf = RwSignal::new(Option::<u32>::None);
    let shelves: Vec<(u32, String)> = (1..=4).map(|n| (n, format!("Shelf {n}"))).collect();
    view! {
        <TextField label="Dish" id="dish" bind=RwSignal::new(String::new()) />
        <Select
            label="Shelf"
            id="where"
            bind=shelf
            options=shelves
        />
        <Stepper
            label="Servings"
            value=amount
            min=1.0
            max=3.0
            step=1.0
            on_change=Callback::new(move |n| amount.set(n))
        />
        <Slider label="Heat" bind=heat />
        <Checkbox label="Vegetarian" id="veg" bind=RwSignal::new(false) />
        {(1..=14)
            .map(|n| {
                view! {
                    <TextField
                        label=format!("Ingredient {n}")
                        id=format!("part-{n}")
                        bind=RwSignal::new(String::new())
                    />
                }
            })
            .collect_view()}
    }
}

#[component]
fn Recipes() -> impl IntoView {
    mark_ready();
    view! {
        <Page>
            <PageHead title="Recipes" />
            <p>
                <a id="soup" class="btn" href="/recipes/tomato-soup">
                    "Tomato soup"
                </a>
            </p>
        </Page>
    }
}

#[component]
fn Recipe() -> impl IntoView {
    mark_ready();
    view! {
        <Page>
            <PageHead title="Tomato soup" back=("Recipes", "/recipes") />
            <p>"Four servings."</p>
        </Page>
    }
}

/// Ten values that change ten times a second, and a button that does nothing.
#[component]
fn Live() -> impl IntoView {
    mark_ready();
    let tick = RwSignal::new(0_u32);
    let timer = set_interval_with_handle(
        move || {
            tick.try_update(|n| *n += 1);
        },
        Duration::from_millis(100),
    );
    on_cleanup(move || {
        if let Ok(timer) = timer {
            timer.clear();
        }
    });
    view! {
        <Page>
            <PageHead title="Live" />
            {(1..=10_u32).map(|n| view! { <p>{n} ": " {move || tick.get() * n}</p> }).collect_view()}
            <Button id="dead-live" label="Nothing" on_click=Callback::new(|()| ()) />
        </Page>
    }
}

/// Many places to press.
#[component]
fn Many() -> impl IntoView {
    mark_ready();
    let shown = RwSignal::new(0_u32);
    view! {
        <Page>
            <PageHead title="Many" />
            <p id="shown">{shown}</p>
            <div class="btn-row">
                {(1..=60)
                    .map(|n| {
                        view! {
                            <button class="btn" type="button" data-many on:click=move |_| shown.update(|s| *s += 1)>
                                {n}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </Page>
    }
}

#[component]
fn Settings() -> impl IntoView {
    mark_ready();
    view! {
        <Page>
            <PageHead title="Settings" />
            <UiLogSection asks=query("asks").is_some() />
        </Page>
    }
}

fn quiet() -> AnyView {
    let entered = RwSignal::new(0_u32);
    let pad = move |id: &'static str, label: &'static str| {
        view! { <Button id=id label=label on_click=Callback::new(move |()| entered.update(|n| *n += 1)) /> }
    };
    view! {
        {state(
            "quiet",
            view! {
                <div class="btn-row">
                    {pad("loud", "Outside")} <Quiet>{pad("quiet-1", "1")} {pad("quiet-2", "2")}</Quiet>
                </div>
                <p id="entered">{entered}</p>
            },
        )}
        {state("not-quiet", view! { <div class="btn-row">{pad("a", "Outside")} {pad("b", "1")} {pad("c", "2")}</div> })}
    }
    .into_any()
}

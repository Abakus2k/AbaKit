//! The layout check's demo app and a page made wrong on purpose (0.13.0).
//!
//! - `/?demo=layout` (also `/recipes?demo=layout` and the other addresses; `&lang=en` for English) is
//!   a whole app that follows docs/layout.md: a start screen, a list, a detail page, a view that
//!   hides the bar and settings, in a frame of six entries. It takes the whole document in place
//!   of the gallery (`main.rs`), because the rules name its addresses: `/` and `/settings`.
//! - `/flows/layout-wrong` breaks several rules at once; the browser test compares what
//!   `assert_layout` says about it.
//!
//! `pages(area)` returns the page this file adds to `area`; `mod.rs` appends it.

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
            slug: "layout-wrong",
            title: "Layout: a screen made wrong",
            about: "0.13.0: what the layout check says about a screen that breaks its rules (the app that follows them is at /?demo=layout).",
            frame: Frame::Bare,
            view: wrong,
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
    query("demo").as_deref() == Some("layout")
}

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
    let lang = query("lang")
        .and_then(|l| Lang::parse(&l))
        .unwrap_or_default();
    let path = Signal::from(use_location().pathname);
    let english = lang == Lang::English;
    let word = move |de: &'static str, en: &'static str| if english { en } else { de };
    let nav = five_places(vec![
        NavLink::new("/", word("Woche", "Week")).with_icon(Icon::Calendar),
        NavLink::new("/recipes", word("Rezepte", "Recipes"))
            .with_icon(Icon::Book)
            .current_under("/cook"),
        NavLink::new("/list", word("Einkauf", "List")).with_icon(Icon::Cart),
        NavLink::new("/pantry", word("Vorrat", "Pantry")).with_icon(Icon::Basket),
        NavLink::new("/guests", word("Gäste", "Guests")).with_icon(Icon::People),
        NavLink::settings(),
    ]);
    let full_screen = Signal::derive(move || path.get().starts_with("/cook"));
    view! {
        <AppFrame app="Cookbook" lang=lang nav=nav path=path full_screen=full_screen>
            <Routes fallback=|| view! { <Page><PageHead title="?" /></Page> }>
                <Route path=path!("/") view=move || week(word) />
                <Route path=path!("/recipes") view=move || recipes(word) />
                <Route path=path!("/recipes/:id") view=move || recipe(word) />
                <Route path=path!("/cook/:id") view=move || cook(word) />
                <Route path=path!("/settings") view=move || settings(word) />
            </Routes>
        </AppFrame>
    }
}

fn week(
    word: impl Fn(&'static str, &'static str) -> &'static str + Copy + Send + 'static,
) -> impl IntoView {
    view! {
        <Page>
            <PageHead
                title=word("Diese Woche", "This week")
                actions=move || view! { <Button label=word("Planen", "Plan") /> }
            />
            <p>{word("Montag: Pfannkuchen.", "Monday: pancakes.")}</p>
        </Page>
    }
}

fn recipes(
    word: impl Fn(&'static str, &'static str) -> &'static str + Copy + Send + 'static,
) -> impl IntoView {
    view! {
        <Page>
            <PageHead title=word("Rezepte", "Recipes") />
            <p>
                <a class="btn" href="/recipes/7">
                    {word("Pfannkuchen", "Pancakes")}
                </a>
            </p>
        </Page>
    }
}

fn recipe(
    word: impl Fn(&'static str, &'static str) -> &'static str + Copy + Send + 'static,
) -> impl IntoView {
    view! {
        <Page>
            <PageHead
                title=word("Pfannkuchen", "Pancakes")
                back=(word("Rezepte", "Recipes"), "/recipes")
            />
            <p>
                <a class="btn" href="/cook/7">
                    {word("Kochen", "Cook")}
                </a>
            </p>
        </Page>
    }
}

fn cook(
    word: impl Fn(&'static str, &'static str) -> &'static str + Copy + Send + 'static,
) -> impl IntoView {
    view! {
        <Page>
            <PageHead
                title=word("Schritt 1", "Step 1")
                back=(word("Rezept", "Recipe"), "/recipes/7")
            />
            <p>{word("Mehl und Eier verrühren.", "Stir flour and eggs.")}</p>
        </Page>
    }
}

fn settings(
    word: impl Fn(&'static str, &'static str) -> &'static str + Copy + Send + 'static,
) -> impl IntoView {
    view! {
        <Page>
            <PageHead title=word("Einstellungen", "Settings") />
            <ThemePicker />
        </Page>
    }
}

/// A screen that breaks the rules of places, icons, settings, title, back link, marked entry and
/// width.
fn wrong() -> AnyView {
    let path = RwSignal::new("/flows/layout-wrong".to_string());
    let nav = vec![
        NavLink::new("/", "Week").with_icon(Icon::Calendar),
        NavLink::new("/recipes", "Recipes").with_icon(Icon::Book),
        NavLink::new("/list", "List").with_icon(Icon::Cart),
        NavLink::new("/pantry", "Pantry").with_icon(Icon::Basket),
        NavLink::new("/profile", "Profile").with_icon(Icon::Person),
        NavLink::new("/guests", "Guests"),
    ];
    view! {
        <AppFrame app="Cookbook" lang=use_lang() nav=nav path=path>
            <Page>
                <h1>"Cookbook"</h1>
                {state(
                    "wrong",
                    view! {
                        <pre>
                            "a_line_that_no_phone_holds_a_line_that_no_phone_holds_a_line_that_no_phone_holds_a_line_that_no_phone_holds_a_line_that_no_phone_holds"
                        </pre>
                    },
                )}
            </Page>
        </AppFrame>
    }
    .into_any()
}

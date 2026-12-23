//! The gallery page of the navigation of 0.13.0: an `AppFrame` with nine entries, at most five
//! places in a phone's bar, the settings entry and long German words. `pages(area)` returns the page
//! this file adds to `area`; `mod.rs` appends it.
//!
//! `?p=<path>` is the current entry (`rezepte`, `haushalt`, `settings`), and `?many=1` puts eight
//! more entries behind More, so the list is higher than a low window.

use aba_ui::*;
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

use super::{Area, Frame, PageDef, state};

/// The page this file adds to `area`.
pub fn pages(area: Area) -> Vec<PageDef> {
    match area {
        Area::Flows => vec![PageDef {
            slug: "nav-places",
            title: "App frame: settings and at most five places",
            about: "0.13.0: the settings entry and five places in a phone's bar, with nine entries.",
            frame: Frame::Bare,
            view,
        }],
        _ => Vec::new(),
    }
}

/// The path, the icon, the German and the English word of each entry but the settings entry.
const ENTRIES: [(&str, Icon, &str, &str); 8] = [
    ("uebersicht", Icon::Calendar, "Übersicht", "Overview"),
    ("wochenplan", Icon::Check, "Wochenplan", "Week plan"),
    ("einkauf", Icon::Cart, "Einkäufe", "Shopping"),
    ("rezepte", Icon::Book, "Rezepte", "Recipes"),
    ("haushalt", Icon::Database, "Haushaltsbuch", "Household"),
    ("vorrat", Icon::Pot, "Vorratskammer", "Pantry"),
    ("gesundheit", Icon::Heart, "Gesundheit", "Health"),
    ("auswertung", Icon::Scale, "Auswertungen", "Reports"),
];

/// The path of an entry's link: the page's own address with `p`, so the gallery stays on it.
fn path_of(href: &str) -> Option<&str> {
    href.split("?p=")
        .nth(1)
        .and_then(|rest| rest.split('&').next())
}

/// The current entry: the link's `p` is the path; the settings entry by the shell's rule.
fn current(href: &str, path: &str) -> bool {
    match path_of(href) {
        Some(p) => path.strip_prefix('/') == Some(p),
        None => nav_active(href, path),
    }
}

fn view() -> AnyView {
    let query = use_query_map();
    let lang = RwSignal::new(use_lang().get_untracked());
    let path = Memo::new(move |_| {
        let p = query
            .read()
            .get("p")
            .filter(|p| !p.is_empty())
            .unwrap_or_else(|| "uebersicht".to_string());
        format!("/{p}")
    });
    // The links keep the gallery's switches.
    let keep: String = {
        let q = query.read_untracked();
        ["scheme", "palette", "lang", "many"]
            .into_iter()
            .filter_map(|key| q.get(key).map(|value| format!("&{key}={value}")))
            .collect()
    };
    let many = query.read_untracked().get("many").is_some();
    let nav = Signal::derive(move || {
        let german = lang.get() == Lang::German;
        let link =
            |p: &str, label: String| NavLink::new(format!("/flows/nav-places?p={p}{keep}"), label);
        let mut nav: Vec<NavLink> = ENTRIES
            .iter()
            .map(|(p, icon, de, en)| {
                link(p, if german { *de } else { *en }.to_string()).with_icon(*icon)
            })
            .collect();
        // The settings entry stands in the middle of the app's list on purpose.
        nav.insert(2, NavLink::settings());
        if many {
            nav.extend((1..=8).map(|n| {
                let word = if german { "Archiv" } else { "Archive" };
                link(&format!("archiv{n}"), format!("{word} {n}")).with_icon(Icon::Clock)
            }));
        }
        five_places(nav)
    });
    view! {
        <AppFrame
            app="Haushalt"
            nav=nav
            path=path
            lang=lang
            current=current
            brand_icon=Icon::Book
        >
            <Page>
                <h1>"Nine places"</h1>
                {state(
                    "nav-places",
                    view! {
                        <div class="btn-row">
                            <Button
                                id="nav-language"
                                label="Deutsch / English"
                                on_click=Callback::new(move |()| {
                                    lang.update(|l| {
                                        *l = match l {
                                            Lang::German => Lang::English,
                                            Lang::English => Lang::German,
                                        }
                                    })
                                })
                            />
                        </div>
                    },
                )}
            </Page>
        </AppFrame>
    }
    .into_any()
}

//! The layout check's demo app, rendered by a server: the maud twin of the gallery's
//! `/?demo=layout`. [`demo_router`] answers the app's own addresses (`/`, `/recipes`,
//! `/recipes/7`, `/settings` and the rest), so a test serves it beside aba-kit's `/aba/` routes on
//! a server of its own, as an app's running server is checked. `?lang=en` for English.

use aba_kit::theme::{DenseShell, NavItem, Shell};
use aba_kit::ui::{Button, Icon, PageHead};
use aba_kit::Lang;
use axum::{Router, extract::Query, response::Html, routing::get};
use maud::{Markup, PreEscaped, html};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Ask {
    lang: Option<String>,
}

/// The demo's shell: six entries, at most five places, settings in the More menu.
fn shell<'a>(menu: &'a [NavItem<'a>]) -> DenseShell<'a> {
    Shell {
        app: "Cookbook",
        nav: &[],
        head: PreEscaped(""),
    }
    .menu(menu)
    .five_places()
}

fn menu(lang: Lang) -> [NavItem<'static>; 6] {
    let word = |de: &'static str, en: &'static str| if lang == Lang::English { en } else { de };
    [
        NavItem::new("/", word("Woche", "Week")).icon(Icon::Calendar),
        NavItem::new("/recipes", word("Rezepte", "Recipes"))
            .icon(Icon::Book)
            .current_under(&["/cook"]),
        NavItem::new("/list", word("Einkauf", "List")).icon(Icon::Cart),
        NavItem::new("/pantry", word("Vorrat", "Pantry")).icon(Icon::Basket),
        NavItem::new("/guests", word("Gäste", "Guests")).icon(Icon::People),
        NavItem::settings(lang),
    ]
}

/// One page of the demo: `path` marks the entry, `content` is the screen.
fn page(
    ask: Ask,
    path: &str,
    title: (&str, &str),
    content: impl FnOnce(Lang) -> Markup,
) -> Html<String> {
    let lang = ask
        .lang
        .as_deref()
        .and_then(Lang::parse)
        .unwrap_or_default();
    let title = if lang == Lang::English {
        title.1
    } else {
        title.0
    };
    let menu = menu(lang);
    Html(
        shell(&menu)
            .page_in(lang, title, path, content(lang))
            .into_string(),
    )
}

fn head(lang: Lang, de: &str, en: &str) -> PageHead {
    PageHead::new(lang, if lang == Lang::English { en } else { de })
}

async fn week(Query(ask): Query<Ask>) -> Html<String> {
    page(ask, "/", ("Diese Woche", "This week"), |lang| {
        let plan = if lang == Lang::English {
            "Plan"
        } else {
            "Planen"
        };
        html! {
            (head(lang, "Diese Woche", "This week").actions(Button::new(plan)))
        }
    })
}

async fn recipes(Query(ask): Query<Ask>) -> Html<String> {
    page(ask, "/recipes", ("Rezepte", "Recipes"), |lang| {
        html! {
            (head(lang, "Rezepte", "Recipes"))
            p { a class="btn" href="/recipes/7" { "Pancakes" } }
        }
    })
}

async fn recipe(Query(ask): Query<Ask>) -> Html<String> {
    page(ask, "/recipes/7", ("Pfannkuchen", "Pancakes"), |lang| {
        let back = if lang == Lang::English {
            "Recipes"
        } else {
            "Rezepte"
        };
        html! {
            (head(lang, "Pfannkuchen", "Pancakes").back(back, "/recipes"))
            p { a class="btn" href="/cook/7" { "Cook" } }
        }
    })
}

async fn settings(Query(ask): Query<Ask>) -> Html<String> {
    page(ask, "/settings", ("Einstellungen", "Settings"), |lang| {
        html! { (head(lang, "Einstellungen", "Settings")) }
    })
}

/// The demo app's addresses.
pub fn demo_router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new()
        .route("/", get(week))
        .route("/recipes", get(recipes))
        .route("/recipes/7", get(recipe))
        .route("/settings", get(settings))
}

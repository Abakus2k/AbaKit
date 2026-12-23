//! The layout check's demo app, rendered by a server: the maud twin of the gallery's
//! `/?demo=layout`. [`demo_router`] answers the app's own addresses (`/`, `/recipes`,
//! `/recipes/7` and `/settings`), so a test serves it beside aba-kit's `/aba/` routes on
//! a server of its own, as an app's running server is checked. `?lang=en` for English.

use aba_kit::Lang;
use aba_kit::theme::{DenseShell, NavItem, Shell};
use aba_kit::ui::{Button, Icon, PageHead};
use axum::{Router, extract::Query, response::Html, routing::get};
use maud::{Markup, PreEscaped, html};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Ask {
    lang: Option<String>,
}

impl Ask {
    fn lang(&self) -> Lang {
        self.lang
            .as_deref()
            .and_then(Lang::parse)
            .unwrap_or_default()
    }
}

/// The word of the demo's language.
fn word(lang: Lang, german: &'static str, english: &'static str) -> &'static str {
    if lang == Lang::English {
        english
    } else {
        german
    }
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
    [
        NavItem::new("/", word(lang, "Woche", "Week")).icon(Icon::Calendar),
        NavItem::new("/recipes", word(lang, "Rezepte", "Recipes"))
            .icon(Icon::Book)
            .current_under(&["/cook"]),
        NavItem::new("/list", word(lang, "Einkauf", "List")).icon(Icon::Cart),
        NavItem::new("/pantry", word(lang, "Vorrat", "Pantry")).icon(Icon::Basket),
        NavItem::new("/guests", word(lang, "Gäste", "Guests")).icon(Icon::People),
        NavItem::settings(lang),
    ]
}

/// One page of the demo at `path`: its head and what is below it.
fn page(lang: Lang, path: &str, title: &str, content: Markup) -> Html<String> {
    let menu = menu(lang);
    Html(
        shell(&menu)
            .page_in(lang, title, path, content)
            .into_string(),
    )
}

async fn week(Query(ask): Query<Ask>) -> Html<String> {
    let lang = ask.lang();
    let title = word(lang, "Diese Woche", "This week");
    let head = PageHead::new(lang, title).actions(Button::new(word(lang, "Planen", "Plan")));
    page(lang, "/", title, html! { (head) })
}

async fn recipes(Query(ask): Query<Ask>) -> Html<String> {
    let lang = ask.lang();
    let title = word(lang, "Rezepte", "Recipes");
    let content = html! {
        (PageHead::new(lang, title))
        p { a class="btn" href="/recipes/7" { (word(lang, "Pfannkuchen", "Pancakes")) } }
    };
    page(lang, "/recipes", title, content)
}

async fn recipe(Query(ask): Query<Ask>) -> Html<String> {
    let lang = ask.lang();
    let title = word(lang, "Pfannkuchen", "Pancakes");
    let content = html! {
        (PageHead::new(lang, title).back(word(lang, "Rezepte", "Recipes"), "/recipes"))
        p { a class="btn" href="/cook/7" { (word(lang, "Kochen", "Cook")) } }
    };
    page(lang, "/recipes/7", title, content)
}

async fn settings(Query(ask): Query<Ask>) -> Html<String> {
    let lang = ask.lang();
    let title = word(lang, "Einstellungen", "Settings");
    page(
        lang,
        "/settings",
        title,
        html! { (PageHead::new(lang, title)) },
    )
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

//! The maud twin of the navigation of 0.13.0, at `/maud/v0130-nav`: a page of its own, because it
//! brings its own shell (nine entries with icons, the settings entry, at most five places).
//! `?at=<path>` is the path the shell marks (`/`, `/rezepte`, `/settings`), `?lang=de|en` the
//! page's language.

use std::collections::HashMap;

use aba_kit::Lang;
use aba_kit::theme::{NavItem, Shell};
use aba_kit::ui::Icon;
use axum::{Router, extract::Query, response::Html, routing::get};
use maud::{PreEscaped, html};

const MENU: &[NavItem] = &[
    NavItem::new("/", "Übersicht").icon(Icon::Calendar),
    NavItem::new("/wochenplan", "Wochenplan").icon(Icon::Check),
    // Named in the middle of the list on purpose: it is drawn last.
    NavItem::settings(Lang::German),
    NavItem::new("/einkauf", "Einkäufe").icon(Icon::Cart),
    NavItem::new("/rezepte", "Rezepte").icon(Icon::Book),
    NavItem::new("/haushalt", "Haushaltsbuch").icon(Icon::Database),
    NavItem::new("/vorrat", "Vorratskammer").icon(Icon::Pot),
    NavItem::new("/gesundheit", "Gesundheit").icon(Icon::Heart),
    NavItem::new("/auswertung", "Auswertungen").icon(Icon::Scale),
];

async fn page(Query(query): Query<HashMap<String, String>>) -> Html<String> {
    let lang = query
        .get("lang")
        .and_then(|l| Lang::parse(l))
        .unwrap_or_default();
    let at = query.get("at").map_or("/", String::as_str);
    let shell = Shell {
        app: "Haushalt",
        nav: &[],
        head: PreEscaped(""),
    }
    .menu(MENU)
    .five_places()
    .brand_icon(Icon::Book);
    Html(
        shell
            .page_in(lang, "Neun Plätze", at, html! { h1 { "Nine places" } })
            .into_string(),
    )
}

pub(super) fn router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new().route("/maud/v0130-nav", get(page))
}

//! Owner: W4 (maud twins). The maud twins' gallery: every twin of `aba_kit::ui` in its states, on
//! pages rendered by aba-kit's maud `Shell`, served by the test server under the production CSP
//! (the same server as the Leptos gallery), so tests/w4_maud.rs tests them as the Leptos pages
//! are tested. Paths start with `/maud`: `/maud` lists the pages, `/maud/<slug>` is one page.
//! A state is a `<section class="gallery-state" data-state="<name>">`, as in the Leptos gallery.
//!
//! Foundation stub: only the index, with no page yet.

use aba_kit::Lang;
use aba_kit::theme::{NavLink, Shell};
use axum::{Router, extract::Query, routing::get};
use maud::{Markup, PreEscaped, html};
use serde::Deserialize;

/// The maud gallery's shell.
const SHELL: Shell = Shell {
    app: "AbaKit maud gallery",
    nav: &[NavLink {
        href: "/maud",
        label: "Pages",
    }],
    head: PreEscaped(""),
};

/// `?lang=de|en` (as the Leptos gallery; German without it).
#[derive(Debug, Deserialize)]
pub struct PageQuery {
    lang: Option<String>,
}

impl PageQuery {
    pub fn lang(&self) -> Lang {
        self.lang
            .as_deref()
            .and_then(Lang::parse)
            .unwrap_or_default()
    }
}

/// The routes of the maud gallery (absolute paths, merged into the test server).
pub fn router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new().route("/maud", get(index))
}

async fn index(Query(query): Query<PageQuery>) -> Markup {
    SHELL.page_in(
        query.lang(),
        "Maud twins",
        "/maud",
        html! {
            h1 { "Maud twins" }
            p class="muted" { "Not built yet: the maud twins (W4)." }
        },
    )
}

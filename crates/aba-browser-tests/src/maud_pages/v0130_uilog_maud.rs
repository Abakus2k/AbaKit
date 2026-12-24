//! 0.13.0: the usage log on server pages: its section and the quiet box in the gallery, and the pages
//! tests/v0130_uilog_maud.rs records on (the receiver is src/uilog_demo.rs).
//!
//! | Path | What |
//! |---|---|
//! | `/maud/usage-log` | `ui_log_section` with and without its page, `quiet` |
//! | `/uilog/start` | a fold, a link, a form that posts back here, a quiet box |
//! | `/uilog/item/{id}` | a page whose address and text hold an id |
//! | `/uilog/third` | a third page |
//! | `/uilog/write` | a low text area, and words |
//! | `/uilog/ask/start`, `/uilog/ask/item/{id}` | the same behind `theme::log_asks` |
//! | `/api/version` | the build, as `aba_kit::http::health_router` answers it |

use aba_kit::Lang;
use aba_kit::theme::{NavLink, Shell, log_asks};
use aba_kit::ui::{quiet, ui_log_section};
use axum::{
    Router,
    extract::Path,
    http::header,
    middleware,
    routing::{get, post},
};
use maud::{Markup, PreEscaped, html};

use super::{Ctx, Page, state};

pub(super) const PAGES: &[Page] = &[Page {
    slug: "usage-log",
    title: "Usage log",
    about: "The log's section of a server page's settings, and a part the log records nothing of.",
    body: section_page,
}];

fn section_page(ctx: &Ctx) -> Markup {
    html! {
        (state("log-page", ui_log_section(ctx.lang, true)))
        (state("log-elsewhere", ui_log_section(ctx.lang, false)))
        (state("log-quiet", quiet(html! { button class="btn" type="button" { "7" } })))
    }
}

const SHELL: Shell = Shell {
    app: "Pantry",
    nav: &[
        NavLink {
            href: "/uilog/start",
            label: "Shelf",
        },
        NavLink {
            href: "/uilog/item/7",
            label: "Ledger",
        },
    ],
    head: PreEscaped(""),
};

fn start(path: &str, saved: bool) -> Markup {
    SHELL.page_current(
        Lang::English,
        "Shelf",
        path,
        html! {
            div class="page-head" { h1 { "Shelf" } }
            @if saved {
                div class="notice ok" { "Saved." }
            }
            section class="card" {
                h2 { "Jars" }
                details class="expander" id="fold" {
                    summary { "More" }
                    button class="btn" type="button" id="inside" { "Inside" }
                }
                p id="words" { "Words that do nothing." }
                p { a class="btn" id="to-item" href="/uilog/item/kx17" { "Open" } }
            }
            form method="post" action=(path) {
                select id="pick" name="pick" aria-label="Kind" {
                    option { "Flour" }
                    option { "Rice" }
                }
                label class="check-line" { input type="checkbox" id="tick" name="tick"; " Full" }
                input type="text" id="name" name="name" aria-label="Name";
                input type="range" id="level" name="level" min="0" max="9" aria-label="Level";
                button class="btn primary" type="submit" id="save" data-ui="save.6eec" { "Save" }
            }
            (quiet(html! {
                div {
                    button class="btn" type="button" id="pad" { "7" }
                    input type="text" id="pad-field" aria-label="Code";
                }
            }))
            p { input type="password" id="secret" aria-label="Secret"; }
            // As a page's own "show password" switch leaves it.
            p { input type="text" id="shown" autocomplete="current-password" aria-label="Shown"; }
        },
    )
}

fn item(id: &str) -> Markup {
    SHELL.page_current(
        Lang::English,
        "Jar",
        "/uilog/item/7",
        html! {
            div class="page-head" { h1 { "Jar " (id) } }
            p id="words" data-entry=(id) { "Entry " (id) }
            p { a class="btn" id="to-third" href="/uilog/third" { "Next" } }
            button class="btn" type="button" id="act" name=(id) { "Weigh " (id) }
        },
    )
}

fn third() -> Markup {
    SHELL.page_current(
        Lang::English,
        "Third",
        "/uilog/third",
        html! {
            div class="page-head" { h1 { "Third" } }
            p { a class="btn" id="back" href="/uilog/start" { "Back" } }
        },
    )
}

fn write() -> Markup {
    SHELL.page_current(
        Lang::English,
        "Write",
        "/uilog/write",
        html! {
            div class="page-head" { h1 { "Write" } }
            textarea class="input" id="long" rows="2" aria-label="Note" {}
            p id="words" { "Words that do nothing." }
        },
    )
}

async fn version() -> ([(header::HeaderName, &'static str); 1], &'static str) {
    (
        [(header::CONTENT_TYPE, "application/json")],
        r#"{"name":"demo","version":"0.0.0","git_sha":"0123456789abcdef0123456789abcdef01234567"}"#,
    )
}

/// The pages the tests record on.
pub(super) fn router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let asking = Router::new()
        .route(
            "/uilog/ask/start",
            get(|| async { start("/uilog/ask/start", false) })
                .post(|| async { start("/uilog/ask/start", true) }),
        )
        .route(
            "/uilog/ask/item/{id}",
            get(|Path(id): Path<String>| async move { item(&id) }),
        )
        .route_layer(middleware::from_fn(log_asks));
    Router::new()
        .route(
            "/uilog/start",
            get(|| async { start("/uilog/start", false) }),
        )
        .route(
            "/uilog/start",
            post(|| async { start("/uilog/start", true) }),
        )
        .route(
            "/uilog/item/{id}",
            get(|Path(id): Path<String>| async move { item(&id) }),
        )
        .route("/uilog/third", get(|| async { third() }))
        .route("/uilog/write", get(|| async { write() }))
        .route("/api/version", get(version))
        .merge(asking)
}
